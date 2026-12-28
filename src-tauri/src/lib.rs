use tauri::Manager;
use tauri_plugin_log::log;
use zeleyy_authenticator_core::{
    self as core_logic,
    db::{init_db, DbState},
    DB_NAME,
};

mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log::info!("Starting application...");

    let builder = tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init());

    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            log::info!("Second instance detected, focusing main window");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_biometry::init());

    #[cfg(target_os = "android")]
    let builder = {
        android_keyring::set_android_keyring_credential_builder().unwrap();
        builder
            .plugin(tauri_plugin_status_bar_color::init())
            .plugin(tauri_plugin_biometric::init())
    };

    let master_key = match core_logic::get_or_create_master_key() {
        Ok(master_key) => master_key,
        Err(e) => {
            log::error!("Failed to initialize master key: {}", e);
            panic!("Failed to initialize master key: {}", e);
        }
    };
    log::info!("Master key initialized successfully");

    builder
        .setup(move |app| {
            let data_root = app
                .path()
                .app_data_dir()
                .expect("Failed to get app_data_dir");

            std::fs::create_dir_all(&data_root).expect("Failed to create app_data_dir");

            let db_path = data_root.join(DB_NAME);
            let conn = init_db(&db_path.to_string_lossy(), &master_key)
                .expect("Failed to initialize database");
            app.manage(DbState::new(conn));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::check_biometry_status,
            commands::set_biometry_status,
            commands::get_accounts,
            commands::add_account,
            commands::update_account,
            commands::delete_account,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
