use rusqlite::{Connection, params};

use crate::models::accounts::{Account, NewAccount, UpdateAccount};

pub fn get_all(conn: &Connection) -> rusqlite::Result<Vec<Account>> {
    let mut stmt = conn.prepare_cached(
        r#"
            SELECT
                account_id
                , issuer
                , account_name
                , secret
                , digits
                , interval
                , created_at
            FROM accounts
        "#,
    )?;
    stmt.query_map([], Account::from_row)?.collect()
}

pub fn create(conn: &Connection, new: NewAccount) -> rusqlite::Result<i64> {
    conn.query_one(
        r#"
            INSERT INTO accounts (issuer, account_name, secret, digits, interval)
            VALUES (?1, ?2, ?3, ?4, ?5)
            RETURNING account_id
        "#,
        params![
            new.issuer,
            new.account_name,
            new.secret,
            new.digits.unwrap_or(6),
            new.interval.unwrap_or(30),
        ],
        |row| row.get(0),
    )
}

pub fn update(conn: &Connection, account_id: i64, update: UpdateAccount) -> rusqlite::Result<()> {
    if update.account_name.is_none() {
        return Ok(());
    };

    conn.execute(
        r#"
            UPDATE accounts
            SET account_name = ?2
            WHERE account_id = ?1
        "#,
        params![account_id, update.account_name],
    )?;

    Ok(())
}

pub fn delete(conn: &Connection, account_id: i64) -> rusqlite::Result<bool> {
    Ok(conn.execute(
        "DELETE FROM accounts WHERE account_id = ?1",
        params![account_id],
    )? > 0)
}
