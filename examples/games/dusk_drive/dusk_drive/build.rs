fn main() {
    // The app's icon in the .exe (Explorer, taskbar, Alt+Tab): resource 1 (CrawRAD).
    //
    // The TARGET, not the host: inside a build script the cfg macros describe
    // the machine compiling, so on Windows they would embed a Windows resource
    // into a WebAssembly or Linux build and the linker would refuse it.
    println!("cargo:rerun-if-changed=app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let _ = embed_resource::compile("app.rc", embed_resource::NONE);
    }
}
