//! Storage of flight tracks in an SQLite database.

use super::LoadedTrack;
use super::track::StoredPoint;
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use updraft_core::{RadioId, UtcInstant};

const MIGRATIONS: &[&str] = &[
    // `parts` is a JSON list with the points of each part, see `StoredPoint`.
    "CREATE TABLE tracks (
    radio_id INTEGER PRIMARY KEY,
    loaded_unix_ms INTEGER NOT NULL,
    server_unix_ms INTEGER NOT NULL,
    parts TEXT NOT NULL
) STRICT",
];

const MAX_AGE_MILLISECONDS: i64 = 6 * 60 * 60 * 1000;
/// A long flight needs about 0.3 MB.
const MAX_TRACKS: i64 = 50;

/// The last flight track of each glider, for up to 50 gliders and 6 hours.
///
/// Each function opens the database at the first call and can block, so it must run on a blocking
/// worker. After a failure, the shell works without the stored tracks and logs a warning.
pub struct TrackStorage {
    path: PathBuf,
    /// `None` if the database cannot be opened.
    connection: OnceLock<Option<Mutex<Connection>>>,
}

impl TrackStorage {
    pub fn new(path: PathBuf) -> Self {
        let connection = OnceLock::new();
        Self { path, connection }
    }

    /// Returns the track of a glider, or `None` if there is none that is at most 6 hours old.
    ///
    /// The age comes from the clock of the device, which can go back. A track can thus be from the
    /// future.
    pub fn get(&self, radio_id: RadioId, now: UtcInstant) -> Option<LoadedTrack> {
        self.run("Could not read a stored flight track", |connection| {
            delete_expired(connection, now)?;
            read(connection, radio_id)
        })
        .flatten()
    }

    /// Stores the track of a glider instead of its last one. With more than 50 tracks, it deletes the
    /// ones from the future first, and then the ones with the oldest responses.
    pub fn insert(&self, radio_id: RadioId, track: &LoadedTrack, now: UtcInstant) {
        self.run("Could not store a flight track", |connection| {
            write(connection, radio_id, track, now)
        });
    }

    pub fn remove(&self, radio_id: RadioId) {
        self.run("Could not delete a stored flight track", |connection| {
            let radio_id = [radio_id.address()];
            connection.execute("DELETE FROM tracks WHERE radio_id = ?1", radio_id)?;
            Ok(())
        });
    }

    /// Returns `None` after a failure and without a usable database.
    fn run<T>(
        &self,
        failure: &'static str,
        action: impl FnOnce(&mut Connection) -> Result<T>,
    ) -> Option<T> {
        let connection = self.connection.get_or_init(|| open(&self.path));
        let mut connection = connection.as_ref()?.lock().unwrap();
        let result = action(&mut connection);
        result
            .inspect_err(|error| tracing::warn!(%error, "{failure}"))
            .ok()
    }
}

fn open(path: &Path) -> Option<Mutex<Connection>> {
    crate::database::open(path, MIGRATIONS, "flight tracks")
        .inspect_err(|error| {
            tracing::warn!(path = %path.display(), %error, "Could not open the stored flight tracks");
        })
        .ok()
        .map(Mutex::new)
}

fn delete_expired(connection: &Connection, now: UtcInstant) -> rusqlite::Result<()> {
    let oldest = now.unix_milliseconds() - MAX_AGE_MILLISECONDS;
    connection.execute("DELETE FROM tracks WHERE loaded_unix_ms < ?1", [oldest])?;
    Ok(())
}

fn read(connection: &Connection, radio_id: RadioId) -> Result<Option<LoadedTrack>> {
    let row = connection
        .query_row(
            "SELECT loaded_unix_ms, server_unix_ms, parts FROM tracks WHERE radio_id = ?1",
            [radio_id.address()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get::<_, String>(2)?)),
        )
        .optional()?;
    let Some((loaded, server_unix_milliseconds, parts)) = row else {
        return Ok(None);
    };
    let parts: Vec<Vec<StoredPoint>> =
        serde_json::from_str(&parts).context("Invalid stored positions")?;
    let parts = parts.into_iter();
    Ok(Some(LoadedTrack {
        server_unix_milliseconds,
        loaded: UtcInstant::from_unix_milliseconds(loaded),
        parts: parts
            .map(|part| part.into_iter().map(Into::into).collect())
            .collect(),
    }))
}

fn write(
    connection: &mut Connection,
    radio_id: RadioId,
    track: &LoadedTrack,
    now: UtcInstant,
) -> Result<()> {
    let parts = track.parts.iter();
    let parts: Vec<Vec<StoredPoint>> = parts
        .map(|part| part.iter().copied().map(Into::into).collect())
        .collect();
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT OR REPLACE INTO tracks VALUES (?1, ?2, ?3, ?4)",
        params![
            radio_id.address(),
            track.loaded.unix_milliseconds(),
            track.server_unix_milliseconds,
            serde_json::to_string(&parts)?,
        ],
    )?;
    delete_expired(&transaction, now)?;
    // Tracks from the future go first. They would otherwise replace each new track after the clock of
    // the device was wrong.
    transaction.execute(
        "DELETE FROM tracks WHERE radio_id NOT IN (
            SELECT radio_id FROM tracks ORDER BY loaded_unix_ms > ?1, loaded_unix_ms DESC LIMIT ?2
        )",
        [now.unix_milliseconds(), MAX_TRACKS],
    )?;
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ogn::flight::track::TrackPoint;
    use claims::{assert_none, assert_ok, assert_some, assert_some_eq};

    const NOW: i64 = 1_798_231_540_000;
    const MINUTE: i64 = 60 * 1000;

    fn time(unix_milliseconds: i64) -> UtcInstant {
        UtcInstant::from_unix_milliseconds(unix_milliseconds)
    }

    fn radio_id(address: u32) -> RadioId {
        assert_some!(RadioId::from_address(address))
    }

    fn parts() -> Vec<Vec<TrackPoint>> {
        let point = |seconds: i64| (NOW + seconds * 1000, 50.05, 7.0503, 902.5).into();
        vec![vec![point(-100), point(-90)], vec![point(-10)]]
    }

    fn insert(storage: &TrackStorage, address: u32, loaded: i64, now: i64) {
        let track = LoadedTrack {
            server_unix_milliseconds: loaded + 1500,
            loaded: time(loaded),
            parts: parts(),
        };
        storage.insert(radio_id(address), &track, time(now));
    }

    /// Returns the addresses of all tracks.
    fn addresses(storage: &TrackStorage) -> Vec<u32> {
        let addresses = storage.run("Could not list the tracks", |connection| {
            let mut statement = connection.prepare("SELECT radio_id FROM tracks ORDER BY 1")?;
            let addresses = statement.query_map([], |row| row.get(0))?;
            Ok(addresses.collect::<rusqlite::Result<_>>()?)
        });
        assert_some!(addresses)
    }

    fn storage(directory: &tempfile::TempDir) -> TrackStorage {
        TrackStorage::new(directory.path().join("data/flight-tracks.sqlite"))
    }

    #[test]
    fn keeps_the_last_track_of_each_glider_after_a_restart() {
        let directory = assert_ok!(tempfile::tempdir());
        let before = storage(&directory);
        insert(&before, 1, NOW - MINUTE, NOW);
        insert(&before, 2, NOW - MINUTE, NOW);
        insert(&before, 1, NOW, NOW);
        drop(before);

        let storage = storage(&directory);
        let track = assert_some!(storage.get(radio_id(1), time(NOW)));
        assert_eq!(track.loaded, time(NOW));
        assert_eq!(track.server_unix_milliseconds, NOW + 1500);
        assert_eq!(track.parts, parts());
        assert_eq!(addresses(&storage), [1, 2]);

        storage.remove(radio_id(1));
        assert_none!(storage.get(radio_id(1), time(NOW)));
        assert_eq!(addresses(&storage), [2]);
    }

    #[test]
    fn deletes_tracks_after_6_hours() {
        let directory = assert_ok!(tempfile::tempdir());
        let storage = storage(&directory);
        insert(&storage, 1, NOW, NOW);
        insert(&storage, 2, NOW + 1, NOW + 1);

        let later = NOW + 6 * 60 * MINUTE;
        assert_some!(storage.get(radio_id(1), time(later)));
        assert_none!(storage.get(radio_id(1), time(later + 1)));
        assert_eq!(addresses(&storage), [2]);

        insert(&storage, 3, later + 2, later + 2);
        assert_eq!(addresses(&storage), [3]);
    }

    #[test]
    fn keeps_the_50_tracks_with_the_newest_responses() {
        let directory = assert_ok!(tempfile::tempdir());
        let storage = storage(&directory);
        for address in 1..=50 {
            insert(&storage, address, NOW + i64::from(address), NOW + 100);
        }
        // Another response for the oldest track makes it the newest one.
        insert(&storage, 1, NOW + 60, NOW + 100);
        insert(&storage, 51, NOW + 61, NOW + 100);

        let expected: Vec<_> = (1..=51).filter(|address| *address != 2).collect();
        assert_eq!(addresses(&storage), expected);
    }

    #[test]
    fn deletes_tracks_from_the_future_first() {
        let directory = assert_ok!(tempfile::tempdir());
        let storage = storage(&directory);
        let future = NOW + 1000 * MINUTE;
        for address in 1..=50 {
            insert(&storage, address, future + i64::from(address), future + 100);
        }
        let track = assert_some!(storage.get(radio_id(1), time(NOW)));
        assert_eq!(track.loaded, time(future + 1));

        insert(&storage, 51, NOW, NOW);
        let expected: Vec<_> = (2..=51).collect();
        assert_eq!(addresses(&storage), expected);
    }

    #[test]
    #[tracing_test::traced_test]
    fn replaces_invalid_positions() {
        let directory = assert_ok!(tempfile::tempdir());
        let storage = storage(&directory);
        insert(&storage, 1, NOW, NOW);
        let update = |connection: &mut Connection| {
            Ok(connection.execute("UPDATE tracks SET parts = '[[[50.05]]]'", [])?)
        };
        assert_some_eq!(storage.run("Could not change the track", update), 1);

        assert_none!(storage.get(radio_id(1), time(NOW)));
        assert!(logs_contain(
            "Could not read a stored flight track error=Invalid stored positions"
        ));
        assert!(!logs_contain("50.05"));

        insert(&storage, 1, NOW, NOW);
        assert_some!(storage.get(radio_id(1), time(NOW)));
    }

    #[test]
    #[tracing_test::traced_test]
    fn works_without_a_database() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = directory.path().join("file");
        assert_ok!(std::fs::write(&file, ""));

        let storage = TrackStorage::new(file.join("flight-tracks.sqlite"));
        insert(&storage, 1, NOW, NOW);
        assert_none!(storage.get(radio_id(1), time(NOW)));
        assert!(logs_contain("Could not open the stored flight tracks"));
    }
}
