fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/suprime-text.ico");
    // Embed the app icon in the Windows executable.
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("packaging/windows/suprime-text.ico");
        resource.compile().expect("embed the Windows icon");
    }
}
