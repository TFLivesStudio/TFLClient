fn main() {
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // The same icon group as the launcher and installer. Windows Explorer
        // and GPUI's Win32 class loader both use resource ID 1.
        winresource::WindowsResource::new()
            .set_icon("../src-tauri/icons/icon.ico")
            .set("ProductName", "TFL Client")
            .set("FileDescription", "TFL Client · GPUI Preview")
            .compile()
            .expect("could not embed the official TFL Client Windows icon");
    }
}
