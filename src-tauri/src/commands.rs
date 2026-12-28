use tauri::State;
use tauri_plugin_log::log::{error, info};
use zeleyy_authenticator_core::{
    create_account_service,
    db::DbState,
    delete_account_service, get_all_accounts_with_codes,
    models::accounts::{AccountWithCode, NewAccount, UpdateAccount},
    update_account_service,
};

use crate::core_logic::{get_secure_flag, set_secure_flag};

#[tauri::command]
pub async fn check_biometry_status() -> Result<bool, String> {
    get_secure_flag("biometry_enabled")
}

#[tauri::command]
pub async fn set_biometry_status(enabled: bool) -> Result<(), String> {
    set_secure_flag("biometry_enabled", enabled)
}

#[tauri::command]
pub async fn get_accounts(db: State<'_, DbState>) -> Result<Vec<AccountWithCode>, String> {
    let conn = db.lock();
    let result = get_all_accounts_with_codes(&conn)?;
    Ok(result)
}

#[tauri::command]
pub async fn add_account(
    db: State<'_, DbState>,
    account_name: String,
    secret: String,
    issuer: Option<String>,
    digits: Option<i64>,
    interval: Option<i64>,
) -> Result<(), String> {
    let account_data = NewAccount {
        account_name,
        secret,
        issuer,
        digits,
        interval,
    };

    let conn = db.lock();

    create_account_service(&conn, account_data).map_err(|e| {
        error!("Failed to insert account into database: {}", e);
        e.to_string()
    })?;

    info!("Account added successfully");
    Ok(())
}

#[tauri::command]
pub async fn update_account(
    db: State<'_, DbState>,
    account_id: i64,
    new_name: String,
) -> Result<(), String> {
    let udpate_data = UpdateAccount {
        account_name: Some(new_name),
    };

    let conn = db.lock();

    update_account_service(&conn, account_id, udpate_data)?;

    Ok(())
}

#[tauri::command]
pub async fn delete_account(db: State<'_, DbState>, account_id: i64) -> Result<(), String> {
    let conn = db.lock();

    delete_account_service(&conn, account_id)?;

    Ok(())
}
