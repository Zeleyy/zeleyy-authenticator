pub mod app;
pub mod pages;
pub mod shared;
pub mod widgets;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const APP_NAME: &str = env!("CARGO_PKG_NAME");
pub const APP_AUTHOR: &str = env!("CARGO_PKG_AUTHORS");
pub const APP_DISPLAY_NAME: &str = env!("CARGO_PKG_DESCRIPTION");
