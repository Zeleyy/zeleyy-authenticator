use gpui_kit::Global;
use std::path::PathBuf;

pub const APP_ID: &str = "com.zeleyy.authenticator";

pub struct AppPaths {
    pub data_root: PathBuf,
}

impl Global for AppPaths {}

impl AppPaths {
    pub fn init() -> Self {
        let data_root = dirs::data_dir()
            .expect("Failed to get app_data_dir")
            .join(APP_ID);

        std::fs::create_dir_all(&data_root).expect("Failed to create app_data_dir");

        Self { data_root }
    }

    pub fn config_file(&self) -> PathBuf {
        self.data_root.join("config.json")
    }
}
