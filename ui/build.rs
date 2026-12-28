fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();

        res.set_icon("resources/windows/icon.ico");

        res.set("FileDescription", "Zeleyy Authenticator");
        res.set("ProductName", "Zeleyy Authenticator");

        res.compile().expect("Не удалось вшить ресурсы Windows");
    }
}
