fn main() {
    println!("cargo:rerun-if-changed=Icons/AppTray.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winres::WindowsResource::new();
        res.set_icon("Icons/AppTray.ico");
        let _ = res.compile();
    }
}
