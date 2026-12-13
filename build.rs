fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/headset.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/headset.ico")
            .compile()
            .expect("embed the Headset Switcher icon");
    }
}
