use include_dir::{Dir, include_dir};
use rusqlite::{Connection, OpenFlags};
use rusqlite_migration::Migrations;
use std::fmt::Write;

static MIGRATIONS_DIR: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/migrations");

pub fn create(database_path: &str, master_key: &[u8; 32]) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open_with_flags(
        database_path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )?;

    let mut hex_key = String::with_capacity(64);
    for byte in master_key {
        let _ = write!(hex_key, "{:02x}", byte);
    }

    conn.execute_batch(&format!("PRAGMA key = \"x'{}'\";", hex_key))?;

    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;

    conn.busy_timeout(std::time::Duration::from_secs(5))?;

    Ok(conn)
}

pub fn init_db(
    database_path: &str,
    master_key: &[u8; 32],
) -> Result<Connection, Box<dyn std::error::Error>> {
    let mut conn = create(database_path, master_key)?;

    let migrations = Migrations::from_directory(&MIGRATIONS_DIR)
        .map_err(|e| format!("Failed to parse migrations directory: {e}"))?;

    migrations
        .to_latest(&mut conn)
        .map_err(|e| format!("Failed to run database migrations: {e}"))?;

    Ok(conn)
}
