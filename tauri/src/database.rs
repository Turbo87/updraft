//! SQLite databases that the app creates and writes.

use rusqlite::Connection;
use std::path::Path;

/// Opens the database at `path` and creates it with its directory if necessary.
///
/// Each migration upgrades the database to the `user_version` that is its position plus one.
/// This replaces an unusable database with an empty one. The warning names the `subject`, for
/// example "flight recording".
///
/// # Errors
///
/// Returns an error when the app cannot create, replace, or migrate the database.
pub fn open(path: &Path, migrations: &[&str], subject: &'static str) -> anyhow::Result<Connection> {
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    let (mut connection, current) = match open_usable(path, migrations) {
        Ok(opened) => opened,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Deleting the unusable {subject}");
            for suffix in ["", "-wal", "-shm"] {
                let mut file = path.as_os_str().to_owned();
                file.push(suffix);
                if let Err(error) = std::fs::remove_file(file)
                    && error.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(error.into());
                }
            }
            open_usable(path, migrations)?
        }
    };
    connection.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    for (version, migration) in (1_i64..)
        .zip(migrations)
        .skip_while(|(version, _)| *version <= current)
    {
        let transaction = connection.transaction()?;
        transaction.execute_batch(migration)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(connection)
}

/// Opens the database and returns its `user_version`. Fails when the
/// database does not pass `PRAGMA quick_check` or is newer than the migrations.
fn open_usable(path: &Path, migrations: &[&str]) -> anyhow::Result<(Connection, i64)> {
    let connection = Connection::open(path)?;
    let check: Vec<String> = connection
        .prepare("PRAGMA quick_check")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    anyhow::ensure!(check == ["ok"], "quick check failed: {}", check.join(" "));
    let current: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let supported = migrations.len() as i64;
    anyhow::ensure!(
        current <= supported,
        "user version {current} is newer than {supported}"
    );
    Ok((connection, current))
}
