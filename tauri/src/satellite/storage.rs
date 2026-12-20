//! Storage of the satellite images in an SQLite database.

use super::images::{Change, ImageTile, SatelliteImages, TileImage};
use super::tiles::Tile;
use rusqlite::{Connection, Row, params};
use std::path::Path;
use time::OffsetDateTime;

const MIGRATIONS: &[&str] = &["CREATE TABLE tiles (
    image_unix_seconds INTEGER NOT NULL,
    x INTEGER NOT NULL,
    y INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    bytes BLOB NOT NULL,
    PRIMARY KEY (image_unix_seconds, x, y)
) STRICT;
CREATE TABLE complete_images (
    unix_seconds INTEGER PRIMARY KEY
) STRICT;"];

/// Loads the stored images, and returns them with a function that stores changes.
///
/// The function queues the changes for a blocking worker, which writes each list in one
/// transaction. Without a usable database, nothing is loaded and stored.
///
/// The worker stops after a failed write, because later changes can depend on the failed one. A
/// complete image would otherwise be stored without all its tiles.
pub fn load(path: &Path) -> (SatelliteImages, impl Fn(Vec<Change>) + Send + use<>) {
    let (connection, images) = match open(path).and_then(|connection| {
        let images = read_or_delete(&connection)?;
        Ok((connection, images))
    }) {
        Ok((connection, images)) => (Some(connection), images),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Could not open the stored satellite images");
            (None, SatelliteImages::default())
        }
    };
    let (sender, receiver) = std::sync::mpsc::channel::<Vec<Change>>();

    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut connection) = connection else {
            return;
        };
        for changes in receiver {
            if let Err(error) = write(&mut connection, &changes) {
                tracing::warn!(%error, "Stopped storing satellite images after a failed write");
                return;
            }
        }
    });

    // The images stay in memory when the worker has stopped.
    let store = move |changes| drop(sender.send(changes));
    (images, store)
}

fn open(path: &Path) -> anyhow::Result<Connection> {
    crate::database::open(path, MIGRATIONS, "satellite images")
}

/// Reads all images. Deletes them when a value is invalid.
fn read_or_delete(connection: &Connection) -> rusqlite::Result<SatelliteImages> {
    read(connection).or_else(|error| {
        tracing::warn!(%error, "Deleting the unreadable satellite images");
        connection
            .execute_batch("BEGIN; DELETE FROM tiles; DELETE FROM complete_images; COMMIT")?;
        Ok(SatelliteImages::default())
    })
}

fn read(connection: &Connection) -> rusqlite::Result<SatelliteImages> {
    let mut tiles =
        connection.prepare("SELECT image_unix_seconds, x, y, media_type, bytes FROM tiles")?;
    let tiles = tiles.query_map([], |row| {
        let time = time(row, 0)?;
        let tile = Tile {
            x: row.get(1)?,
            y: row.get(2)?,
        };
        let image = TileImage {
            media_type: row.get(3)?,
            bytes: row.get(4)?,
        };
        Ok((ImageTile { time, tile }, image))
    })?;
    let tiles = tiles.collect::<rusqlite::Result<Vec<_>>>()?;
    let mut complete = connection.prepare("SELECT unix_seconds FROM complete_images")?;
    let complete = complete.query_map([], |row| time(row, 0))?;
    let complete = complete.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(SatelliteImages::from_stored(tiles, complete))
}

fn time(row: &Row<'_>, column: usize) -> rusqlite::Result<OffsetDateTime> {
    let seconds = row.get(column)?;
    OffsetDateTime::from_unix_timestamp(seconds)
        .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(column, seconds))
}

/// Writes all changes in one transaction.
fn write(connection: &mut Connection, changes: &[Change]) -> rusqlite::Result<()> {
    let transaction = connection.transaction()?;
    for change in changes {
        match change {
            Change::Tile(ImageTile { time, tile }, image) => transaction.execute(
                "INSERT OR REPLACE INTO tiles VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    time.unix_timestamp(),
                    tile.x,
                    tile.y,
                    image.media_type,
                    image.bytes
                ],
            )?,
            Change::Complete(time) => transaction.execute(
                "INSERT OR REPLACE INTO complete_images VALUES (?1)",
                [time.unix_timestamp()],
            )?,
            Change::Delete(time) => {
                let time = [time.unix_timestamp()];
                transaction.execute("DELETE FROM tiles WHERE image_unix_seconds = ?1", time)?;
                transaction.execute("DELETE FROM complete_images WHERE unix_seconds = ?1", time)?
            }
        };
    }
    transaction.commit()
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_ok, assert_some};
    use std::path::PathBuf;
    use std::time::{Duration, Instant};
    use time::macros::datetime;

    const OLD: OffsetDateTime = datetime!(2026-12-19 12:00 UTC);
    const NEW: OffsetDateTime = datetime!(2026-12-19 12:10 UTC);

    fn tile(time: OffsetDateTime, x: u32) -> ImageTile {
        let tile = Tile { x, y: 43 };
        ImageTile { time, tile }
    }

    fn change(time: OffsetDateTime, x: u32) -> Change {
        let image = TileImage {
            media_type: "image/jpeg".into(),
            bytes: vec![x as u8],
        };
        Change::Tile(tile(time, x), image)
    }

    /// Returns the path of a database with a complete old image and one tile of a new image.
    fn database(directory: &tempfile::TempDir) -> PathBuf {
        let path = directory.path().join("data/satellite.sqlite");
        let mut connection = assert_ok!(open(&path));
        let changes = [change(OLD, 67), Change::Complete(OLD), change(NEW, 68)];
        assert_ok!(write(&mut connection, &changes));
        path
    }

    #[test]
    fn loads_the_stored_images() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = database(&directory);

        let (images, _) = load(&path);

        let image = assert_some!(images.get(tile(OLD, 67)));
        assert_eq!(image.media_type, "image/jpeg");
        assert_eq!(image.bytes, [67]);
        assert_some!(images.get(tile(NEW, 68)));
        assert_eq!(images.times(), [(OLD, true), (NEW, false)]);
    }

    #[test]
    fn deletes_an_image_with_all_its_tiles() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = database(&directory);
        let mut connection = assert_ok!(open(&path));

        assert_ok!(write(&mut connection, &[Change::Delete(OLD)]));

        let (images, _) = load(&path);
        assert_eq!(images.times(), [(NEW, false)]);
        let complete = connection.query_row("SELECT count(*) FROM complete_images", [], |row| {
            row.get::<_, i64>(0)
        });
        assert_eq!(assert_ok!(complete), 0);
    }

    #[test]
    #[tracing_test::traced_test]
    fn replaces_an_unusable_database() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = directory.path().join("satellite.sqlite");
        assert_ok!(std::fs::write(&path, "This is not a database."));

        let (images, _) = load(&path);

        assert_eq!(images.times(), []);
        assert!(logs_contain("Deleting the unusable satellite images"));
        assert_ok!(write(&mut assert_ok!(open(&path)), &[change(OLD, 67)]));
        assert_eq!(load(&path).0.times(), [(OLD, false)]);
    }

    #[test]
    #[tracing_test::traced_test]
    fn deletes_images_with_invalid_values() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = database(&directory);
        let connection = assert_ok!(open(&path));
        assert_ok!(connection.execute("UPDATE tiles SET x = -1 WHERE x = 67", []));

        assert_eq!(load(&path).0.times(), []);

        assert!(logs_contain("Deleting the unreadable satellite images"));
        let tiles =
            connection.query_row("SELECT count(*) FROM tiles", [], |row| row.get::<_, i64>(0));
        assert_eq!(assert_ok!(tiles), 0);
    }

    #[test]
    #[tracing_test::traced_test]
    fn works_without_a_database() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = directory.path().join("file");
        assert_ok!(std::fs::write(&file, ""));

        let (images, store) = load(&file.join("satellite.sqlite"));
        store(vec![change(OLD, 67)]);

        assert_eq!(images.times(), []);
        assert!(logs_contain("Could not open the stored satellite images"));
    }

    /// A later change can depend on the failed one, for example a complete image on its tiles.
    #[test]
    fn stores_nothing_after_a_failed_write() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = database(&directory);
        let (_, store) = load(&path);
        let connection = assert_ok!(open(&path));
        assert_ok!(connection.execute_batch(
            "CREATE TRIGGER fail BEFORE INSERT ON tiles WHEN NEW.x = 69
            BEGIN SELECT RAISE(ABORT, 'failed'); END"
        ));

        store(vec![change(NEW, 67)]);
        store(vec![change(NEW, 69)]);
        store(vec![Change::Complete(NEW)]);
        drop(store);

        let start = Instant::now();
        while load(&path).0.get(tile(NEW, 67)).is_none() {
            assert!(start.elapsed() < Duration::from_secs(10), "no write");
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(load(&path).0.times(), [(OLD, true), (NEW, false)]);
    }
}
