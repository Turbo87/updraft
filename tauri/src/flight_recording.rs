use rusqlite::{Connection, OpenFlags, Transaction};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use updraft_core::{Sample, StoredSample, TrailSample, UtcInstant, Velocity};
use updraft_geo::LatLon;
use updraft_units::{Length, MslAltitude, Speed};

const MIGRATIONS: &[&str] = &[
    "CREATE TABLE samples (
    utc_ms INTEGER NOT NULL,
    latitude_deg REAL NOT NULL,
    longitude_deg REAL NOT NULL,
    altitude_msl_m REAL,
    vario_mps REAL,
    netto_mps REAL,
    relative_vario_mps REAL,
    terrain_elevation_m REAL,
    wind_east_mps REAL,
    wind_north_mps REAL
) STRICT",
    // Each existing sample uses its fix UTC as the system UTC.
    "CREATE TABLE samples_2 (
    utc_ms INTEGER NOT NULL,
    latitude_deg REAL NOT NULL,
    longitude_deg REAL NOT NULL,
    altitude_msl_m REAL,
    vario_mps REAL,
    netto_mps REAL,
    relative_vario_mps REAL,
    terrain_elevation_m REAL,
    wind_east_mps REAL,
    wind_north_mps REAL,
    system_utc_ms INTEGER NOT NULL
) STRICT;
INSERT INTO samples_2 SELECT *, utc_ms FROM samples ORDER BY rowid;
DROP TABLE samples;
ALTER TABLE samples_2 RENAME TO samples;",
    "ALTER TABLE samples ADD COLUMN vertical_speed_mps REAL",
    "ALTER TABLE samples ADD COLUMN estimated_netto_mps REAL;
ALTER TABLE samples ADD COLUMN estimated_relative_vario_mps REAL;",
    "ALTER TABLE samples ADD COLUMN engine_noise_level INTEGER",
    "CREATE TABLE removed_engine_runs (start_utc_ms INTEGER PRIMARY KEY) STRICT",
];

#[derive(Clone, Copy, Debug)]
pub enum RecordingWrite {
    StartRecording(StoredSample),
    RecordSample(StoredSample),
    DiscardRecording,
    /// See [`Effect::SetEngineRunRemoved`](updraft_core::Effect::SetEngineRunRemoved).
    SetEngineRunRemoved {
        start: UtcInstant,
        removed: bool,
    },
}

/// Stores the current flight recording in `state.sqlite`.
pub struct FlightRecording {
    connection: Connection,
    write_fails: bool,
}

impl FlightRecording {
    /// Replaces an unusable database with an empty one.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let connection = crate::database::open(path, MIGRATIONS, "flight recording")?;
        Ok(Self {
            connection,
            write_fails: false,
        })
    }

    /// Runs one transaction for the write. `system_utc` is the shell UTC at
    /// which the core emitted the write.
    pub fn write(
        &mut self,
        write: &RecordingWrite,
        system_utc: UtcInstant,
    ) -> rusqlite::Result<()> {
        let transaction = self.connection.transaction()?;
        match write {
            RecordingWrite::StartRecording(stored) => {
                delete_all(&transaction)?;
                insert(&transaction, stored, system_utc)?;
            }
            RecordingWrite::RecordSample(stored) => insert(&transaction, stored, system_utc)?,
            RecordingWrite::DiscardRecording => delete_all(&transaction)?,
            RecordingWrite::SetEngineRunRemoved { start, removed } => {
                let sql = match removed {
                    true => "INSERT OR IGNORE INTO removed_engine_runs VALUES (?1)",
                    false => "DELETE FROM removed_engine_runs WHERE start_utc_ms = ?1",
                };
                transaction.execute(sql, [start.unix_milliseconds()])?;
            }
        }
        transaction.commit()
    }

    /// Writes the effect. Logs only the first failure of a series and the
    /// next success, because a source can give several samples each second.
    pub fn record(&mut self, write: RecordingWrite, system_utc: UtcInstant) {
        match (self.write(&write, system_utc), self.write_fails) {
            (Err(error), false) => {
                tracing::warn!(%error, "Could not write the flight recording");
                self.write_fails = true;
            }
            (Ok(()), true) => {
                tracing::info!("Resumed writing the flight recording");
                self.write_fails = false;
            }
            _ => {}
        }
    }

    fn stored_recording(&self) -> rusqlite::Result<StoredRecording> {
        let mut statement = self.connection.prepare(&format!(
            "SELECT {SAMPLE_COLUMNS}, terrain_elevation_m, system_utc_ms FROM samples ORDER BY rowid"
        ))?;
        let mut recording = StoredRecording {
            removed_engine_runs: self.removed_engine_runs()?,
            ..StoredRecording::default()
        };
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            recording.samples.push(StoredSample {
                sample: sample(row)?,
                terrain_elevation_meters: row.get(13)?,
            });
            recording.stored_utc = Some(UtcInstant::from_unix_milliseconds(row.get(14)?));
        }
        Ok(recording)
    }

    fn removed_engine_runs(&self) -> rusqlite::Result<BTreeSet<UtcInstant>> {
        let sql = "SELECT start_utc_ms FROM removed_engine_runs";
        let mut statement = self.connection.prepare(sql)?;
        let starts = statement.query_map([], |row| row.get(0))?;
        let starts = starts.map(|start| start.map(UtcInstant::from_unix_milliseconds));
        starts.collect()
    }
}

/// The flight recording that `load()` reads for the restore.
#[derive(Debug, Default, PartialEq)]
pub struct StoredRecording {
    /// The samples in recording order.
    pub samples: Vec<StoredSample>,
    /// The shell UTC at which the shell stored the last sample.
    pub stored_utc: Option<UtcInstant>,
    /// The starts of the engine runs that the pilot removed.
    pub removed_engine_runs: BTreeSet<UtcInstant>,
}

/// The columns that `sample()` reads, in order.
const SAMPLE_COLUMNS: &str = "utc_ms, latitude_deg, longitude_deg, altitude_msl_m, vario_mps,
    netto_mps, relative_vario_mps, wind_east_mps, wind_north_mps, vertical_speed_mps,
    estimated_netto_mps, estimated_relative_vario_mps, engine_noise_level";

fn sample(row: &rusqlite::Row<'_>) -> rusqlite::Result<Sample> {
    let speed = |value: Option<f64>| value.map(Speed::from_meters_per_second);
    let wind_east = speed(row.get(7)?);
    let wind_north = speed(row.get(8)?);
    Ok(Sample {
        utc: UtcInstant::from_unix_milliseconds(row.get(0)?),
        position: LatLon::from_degrees(row.get(1)?, row.get(2)?),
        altitude_msl: row
            .get::<_, Option<f64>>(3)?
            .map(|meters| MslAltitude::new(Length::from_meters(meters))),
        vario: speed(row.get(4)?),
        vertical_speed: speed(row.get(9)?),
        netto: speed(row.get(5)?),
        relative_vario: speed(row.get(6)?),
        estimated_netto: speed(row.get(10)?),
        estimated_relative_vario: speed(row.get(11)?),
        engine_noise_level: row.get(12)?,
        wind: wind_east
            .zip(wind_north)
            .map(|(east, north)| Velocity { east, north }),
    })
}

/// Opens the flight recording and reads it for the restore.
///
/// The returned writer stores the recording effects in order on a blocking
/// worker. When the database cannot be opened, the restore is empty and the
/// writer drops all writes.
pub fn load(path: PathBuf) -> (StoredRecording, impl Fn(RecordingWrite) + Send + 'static) {
    let (recording, stored) = match FlightRecording::open(&path) {
        Ok(recording) => {
            let stored = recording.stored_recording().unwrap_or_else(|error| {
                tracing::error!(path = %path.display(), %error, "Could not read the flight recording");
                StoredRecording::default()
            });
            (Some(recording), stored)
        }
        Err(error) => {
            tracing::error!(path = %path.display(), %error, "Could not open the flight recording");
            (None, StoredRecording::default())
        }
    };
    let (sender, receiver) = std::sync::mpsc::channel();

    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut recording) = recording else {
            return;
        };
        for (write, system_utc) in receiver {
            recording.record(write, system_utc);
        }
    });

    let writer = move |write| {
        let system_utc = UtcInstant::from_offset_date_time(time::OffsetDateTime::now_utc());
        let _ = sender.send((write, system_utc));
    };
    (stored, writer)
}

/// The path of `state.sqlite`.
pub struct FlightRecordingPath(pub PathBuf);

/// Reads the samples with a UTC at or after `since` in Unix milliseconds.
///
/// The read uses a separate read-only connection, so it does not wait for
/// the writer.
pub fn trail_samples(path: &Path, since: i64) -> rusqlite::Result<Vec<TrailSample>> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut statement = connection.prepare(&format!(
        "SELECT {SAMPLE_COLUMNS}, terrain_elevation_m FROM samples
        WHERE utc_ms >= ?1 ORDER BY rowid"
    ))?;
    statement
        .query_map([since], |row| {
            Ok(TrailSample::new(&sample(row)?, row.get(13)?))
        })?
        .collect()
}

fn delete_all(transaction: &Transaction<'_>) -> rusqlite::Result<()> {
    transaction.execute_batch("DELETE FROM samples; DELETE FROM removed_engine_runs;")
}

fn insert(
    transaction: &Transaction<'_>,
    stored: &StoredSample,
    system_utc: UtcInstant,
) -> rusqlite::Result<()> {
    let sample = &stored.sample;
    let meters_per_second = |speed: Option<Speed>| speed.map(Speed::as_meters_per_second);
    transaction.execute(
        "INSERT INTO samples VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        rusqlite::params![
            sample.utc.unix_milliseconds(),
            sample.position.latitude().as_degrees(),
            sample.position.longitude().as_degrees(),
            sample
                .altitude_msl
                .map(|altitude| altitude.into_inner().as_meters()),
            meters_per_second(sample.vario),
            meters_per_second(sample.netto),
            meters_per_second(sample.relative_vario),
            stored.terrain_elevation_meters,
            meters_per_second(sample.wind.map(|wind| wind.east)),
            meters_per_second(sample.wind.map(|wind| wind.north)),
            system_utc.unix_milliseconds(),
            meters_per_second(sample.vertical_speed),
            meters_per_second(sample.estimated_netto),
            meters_per_second(sample.estimated_relative_vario),
            sample.engine_noise_level,
        ],
    )?;
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use RecordingWrite::{DiscardRecording, RecordSample, SetEngineRunRemoved, StartRecording};
    use claims::{assert_err, assert_ok};

    pub const SYSTEM_UTC: UtcInstant = UtcInstant::from_unix_milliseconds(9_000);

    pub const POSITION: (f64, f64) = (46.0, 2.0);

    pub fn sample(utc: i64, (latitude, longitude): (f64, f64)) -> Sample {
        Sample {
            utc: UtcInstant::from_unix_milliseconds(utc),
            position: LatLon::from_degrees(latitude, longitude),
            altitude_msl: Some(MslAltitude::new(Length::from_meters(1200.0))),
            vario: Some(Speed::from_meters_per_second(1.5)),
            vertical_speed: Some(Speed::from_meters_per_second(1.25)),
            netto: Some(Speed::from_meters_per_second(2.0)),
            relative_vario: Some(Speed::from_meters_per_second(1.0)),
            estimated_netto: Some(Speed::from_meters_per_second(1.75)),
            estimated_relative_vario: Some(Speed::from_meters_per_second(0.75)),
            engine_noise_level: Some(345),
            wind: Some(Velocity {
                east: Speed::from_meters_per_second(-3.0),
                north: Speed::from_meters_per_second(4.0),
            }),
        }
    }

    /// A sample at [`POSITION`] with a terrain elevation of 100 m.
    pub fn stored(utc: i64) -> StoredSample {
        StoredSample {
            sample: sample(utc, POSITION),
            terrain_elevation_meters: Some(100.0),
        }
    }

    /// A sample without a terrain elevation.
    pub fn without_terrain(sample: Sample) -> StoredSample {
        StoredSample {
            sample,
            terrain_elevation_meters: None,
        }
    }

    fn set_removed(start: i64, removed: bool) -> RecordingWrite {
        let start = UtcInstant::from_unix_milliseconds(start);
        SetEngineRunRemoved { start, removed }
    }

    /// Reads the committed rows through a separate connection.
    fn rows(path: &Path) -> Vec<Vec<rusqlite::types::Value>> {
        let connection = assert_ok!(Connection::open(path));
        let mut statement = assert_ok!(connection.prepare("SELECT * FROM samples ORDER BY rowid"));
        let columns = statement.column_count();
        let rows = assert_ok!(statement.query_map([], |row| {
            (0..columns).map(|index| row.get(index)).collect()
        }));
        assert_ok!(rows.collect())
    }

    #[test]
    fn migrates_a_new_database_in_a_new_directory_to_version_6() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("data/state.sqlite");
        assert_ok!(FlightRecording::open(&path));

        let connection = assert_ok!(Connection::open(&path));
        let version: u32 =
            assert_ok!(connection.pragma_query_value(None, "user_version", |row| row.get(0)));
        assert_eq!(version, 6);
        let journal_mode: String =
            assert_ok!(connection.pragma_query_value(None, "journal_mode", |row| row.get(0)));
        assert_eq!(journal_mode, "wal");
        let schema: Vec<String> = assert_ok!(
            assert_ok!(connection.prepare("SELECT sql FROM sqlite_schema"))
                .query_map([], |row| row.get(0))
                .and_then(Iterator::collect)
        );
        insta::assert_snapshot!(schema.join("\n"));
    }

    #[test]
    fn migration_2_keeps_the_samples_and_uses_their_utc_as_the_system_utc() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let connection = assert_ok!(Connection::open(&path));
        assert_ok!(connection.execute_batch(MIGRATIONS[0]));
        assert_ok!(connection.execute_batch(
            "INSERT INTO samples VALUES (2000, 46.0, 2.0, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
            INSERT INTO samples VALUES (1000, 50.0, 20.0, 1200.0, 1.5, 2.0, 1.0, 100.0, -3.0, 4.0);
            PRAGMA user_version = 1;"
        ));
        drop(connection);

        assert_ok!(FlightRecording::open(&path));

        assert_eq!(user_version(&path), 6);
        insta::assert_debug_snapshot!(rows(&path));
    }

    #[test]
    fn migrations_read_the_new_values_of_older_samples_as_null() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let connection = assert_ok!(Connection::open(&path));
        assert_ok!(connection.execute_batch(MIGRATIONS[0]));
        assert_ok!(connection.execute_batch(MIGRATIONS[1]));
        assert_ok!(connection.execute_batch(
            "INSERT INTO samples VALUES (1000, 46.0, 2.0, 1200.0, 1.5, 2.0, 1.0, 100.0, -3.0, 4.0, 9000);
            PRAGMA user_version = 2;"
        ));
        drop(connection);

        let (restored, _) = load(path.clone());

        assert_eq!(user_version(&path), 6);
        let mut expected = sample(1_000, POSITION);
        expected.vertical_speed = None;
        expected.estimated_netto = None;
        expected.estimated_relative_vario = None;
        expected.engine_noise_level = None;
        assert_eq!(
            restored.samples,
            [StoredSample {
                sample: expected,
                terrain_elevation_meters: Some(100.0),
            }]
        );
    }

    #[test]
    fn commits_each_write_with_the_terrain_elevation_of_the_sample() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));

        assert_ok!(recording.write(&StartRecording(stored(1_000)), SYSTEM_UTC));
        assert_eq!(rows(&path).len(), 1);
        let uncovered = without_terrain(sample(2_000, (50.0, 20.0)));
        assert_ok!(recording.write(&RecordSample(uncovered), SYSTEM_UTC));
        insta::assert_debug_snapshot!(rows(&path));
    }

    #[test]
    fn start_recording_replaces_all_samples() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        for utc in [1_000, 2_000] {
            assert_ok!(recording.write(&RecordSample(stored(utc)), SYSTEM_UTC));
        }

        assert_ok!(recording.write(&StartRecording(stored(3_000)), SYSTEM_UTC));

        let utc: Vec<_> = rows(&path).into_iter().map(|row| row[0].clone()).collect();
        assert_eq!(utc, [rusqlite::types::Value::Integer(3_000)]);
    }

    #[test]
    fn failed_start_recording_keeps_the_previous_samples() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        assert_ok!(recording.write(&RecordSample(stored(1_000)), SYSTEM_UTC));

        // SQLite stores NaN as NULL, which the `NOT NULL` latitude rejects.
        let invalid = without_terrain(sample(2_000, (f64::NAN, 2.0)));
        let error = assert_err!(recording.write(&StartRecording(invalid), SYSTEM_UTC));
        assert_eq!(
            error.to_string(),
            "NOT NULL constraint failed: samples.latitude_deg"
        );

        assert_eq!(rows(&path).len(), 1);
    }

    #[test]
    fn discard_recording_deletes_all_samples() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        for utc in [1_000, 2_000] {
            assert_ok!(recording.write(&RecordSample(stored(utc)), SYSTEM_UTC));
        }

        assert_ok!(recording.write(&DiscardRecording, SYSTEM_UTC));

        assert_eq!(rows(&path), Vec::<Vec<rusqlite::types::Value>>::new());
    }

    #[test]
    fn start_recording_and_discard_recording_delete_the_removed_engine_runs() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        for write in [StartRecording(stored(1_000)), DiscardRecording] {
            assert_ok!(recording.write(&set_removed(1_000, true), SYSTEM_UTC));
            let removed = assert_ok!(recording.stored_recording()).removed_engine_runs;
            assert_eq!(removed.len(), 1);

            assert_ok!(recording.write(&write, SYSTEM_UTC));

            let removed = assert_ok!(recording.stored_recording()).removed_engine_runs;
            assert_eq!(removed, BTreeSet::new());
        }
    }

    #[test]
    fn load_reads_the_samples_in_recording_order_and_the_other_values() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        let mut partial = sample(2_000, (50.0, 20.0));
        partial.altitude_msl = None;
        partial.engine_noise_level = None;
        partial.wind = None;
        assert_ok!(recording.write(&StartRecording(stored(1_000)), SYSTEM_UTC));
        let stored_utc = UtcInstant::from_unix_milliseconds(9_500);
        assert_ok!(recording.write(&RecordSample(without_terrain(partial)), stored_utc));
        for (start, removed) in [(1_000, true), (2_000, true), (2_000, false)] {
            assert_ok!(recording.write(&set_removed(start, removed), SYSTEM_UTC));
        }
        drop(recording);

        let (restored, _) = load(path);

        assert_eq!(
            restored,
            StoredRecording {
                samples: vec![stored(1_000), without_terrain(partial),],
                stored_utc: Some(stored_utc),
                removed_engine_runs: [UtcInstant::from_unix_milliseconds(1_000)].into(),
            }
        );
    }

    #[test]
    #[tracing_test::traced_test]
    fn load_without_a_usable_database_restores_nothing() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("file");
        std::fs::write(&file, "").unwrap();

        let (restored, _) = load(file.join("state.sqlite"));

        assert_eq!(restored, StoredRecording::default());
        assert!(logs_contain("ERROR"));
        assert!(logs_contain("Could not open the flight recording"));
    }

    /// Accepts only the expected log lines, each with its level and message.
    fn only_logs(lines: &[&str], expected: &[(&str, &str)]) -> Result<(), String> {
        let matches = lines.len() == expected.len()
            && lines.iter().zip(expected).all(|(line, (level, message))| {
                line.contains(&format!(" {level} ")) && line.contains(message)
            });
        if matches {
            Ok(())
        } else {
            Err(format!("expected {expected:?}, got {lines:#?}"))
        }
    }

    fn user_version(path: &Path) -> i64 {
        let connection = assert_ok!(Connection::open(path));
        assert_ok!(connection.pragma_query_value(None, "user_version", |row| row.get(0)))
    }

    #[test]
    #[tracing_test::traced_test]
    fn load_replaces_a_corrupt_database_with_an_empty_one() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        assert_ok!(recording.write(&StartRecording(stored(1_000)), SYSTEM_UTC));
        drop(recording);
        // Page 2 is the root page of the `samples` table.
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[4096..8192].fill(0xff);
        std::fs::write(&path, bytes).unwrap();

        let (restored, _) = load(path.clone());

        assert_eq!(restored, StoredRecording::default());
        assert_eq!(rows(&path), Vec::<Vec<rusqlite::types::Value>>::new());
        assert_eq!(user_version(&path), 6);
        logs_assert(|lines| {
            only_logs(lines, &[("WARN", "Deleting the unusable flight recording")])
        });
    }

    #[test]
    #[tracing_test::traced_test]
    fn load_replaces_a_database_with_a_newer_version_with_an_empty_one() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        assert_ok!(recording.write(&StartRecording(stored(1_000)), SYSTEM_UTC));
        drop(recording);
        let connection = assert_ok!(Connection::open(&path));
        assert_ok!(connection.pragma_update(None, "user_version", 7));
        drop(connection);

        let (restored, _) = load(path.clone());

        assert_eq!(restored, StoredRecording::default());
        assert_eq!(rows(&path), Vec::<Vec<rusqlite::types::Value>>::new());
        assert_eq!(user_version(&path), 6);
        logs_assert(|lines| {
            only_logs(lines, &[("WARN", "Deleting the unusable flight recording")])
        });
    }

    #[test]
    #[tracing_test::traced_test]
    fn writes_continue_after_a_write_failure() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path));
        recording.record(StartRecording(stored(1_000)), SYSTEM_UTC);

        // SQLite stores NaN as NULL, which the `NOT NULL` latitude rejects.
        for utc in [2_000, 3_000] {
            let invalid = without_terrain(sample(utc, (f64::NAN, 2.0)));
            recording.record(RecordSample(invalid), SYSTEM_UTC);
        }
        recording.record(RecordSample(stored(4_000)), SYSTEM_UTC);
        recording.record(RecordSample(stored(5_000)), SYSTEM_UTC);

        let utc: Vec<_> = rows(&path).into_iter().map(|row| row[0].clone()).collect();
        assert_eq!(
            utc,
            [1_000, 4_000, 5_000].map(rusqlite::types::Value::Integer)
        );
        logs_assert(|lines| {
            only_logs(
                lines,
                &[
                    ("WARN", "Could not write the flight recording"),
                    ("INFO", "Resumed writing the flight recording"),
                ],
            )
        });
    }
}
