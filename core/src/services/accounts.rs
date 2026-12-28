use rusqlite::Connection;

use crate::{
    db::repository,
    generate_code_from_raw_secret, get_now_secs,
    models::accounts::{AccountWithCode, NewAccount, UpdateAccount},
};

pub fn get_all_accounts_with_codes(conn: &Connection) -> Result<Vec<AccountWithCode>, String> {
    let accounts = repository::accounts::get_all(conn).map_err(|e| e.to_string())?;

    let result = accounts
        .into_iter()
        .map(|acc| {
            let interval = acc.interval as u64;
            let now = get_now_secs();
            let code = generate_code_from_raw_secret(&acc.secret, interval, acc.digits as u32, now);

            AccountWithCode {
                account_id: acc.account_id,
                issuer: acc.issuer,
                account_name: acc.account_name,
                code,
                digits: acc.digits,
                expires_at: now + (interval - (now % interval)),
                interval: interval as i64,
            }
        })
        .collect();

    Ok(result)
}

pub fn create_account(conn: &Connection, mut account: NewAccount) -> Result<i64, String> {
    account.secret = crate::totp::utils::clean_secret(&account.secret);
    crate::totp::utils::validate_secret(&account.secret)?;

    let generated_id = repository::accounts::create(conn, account).map_err(|e| e.to_string())?;

    Ok(generated_id)
}

pub fn update_account(
    conn: &Connection,
    account_id: i64,
    update: UpdateAccount,
) -> Result<(), String> {
    if update
        .account_name
        .as_deref()
        .is_none_or(|name| name.trim().is_empty())
    {
        return Err("Account name cannot be empty".to_string());
    }

    repository::accounts::update(conn, account_id, update).map_err(|e| e.to_string())
}

pub fn delete_account(conn: &Connection, account_id: i64) -> Result<bool, String> {
    repository::accounts::delete(conn, account_id).map_err(|e| e.to_string())
}
