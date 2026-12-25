fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon/pickup-tuner.ico");

    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icon/pickup-tuner.ico")
        .set("ProductName", "Pickup Tuner")
        .set("FileDescription", "Pickup Tuner")
        .compile()
        .expect("failed to embed the Windows icon resource");
}
