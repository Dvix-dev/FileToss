fn main() {
    println!("cargo:rerun-if-changed=static/favicon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("static/favicon.ico");
        res.set("ProductName", "FileToss");
        res.set("FileDescription", "FileToss - find what fills your PC");
        if let Err(e) = res.compile() {
            // Keep the build usable on minimal toolchains without rc.exe.
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
}
