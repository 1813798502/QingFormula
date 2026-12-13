fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=app.rc");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let obj = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.o");
        let status = std::process::Command::new("windres")
            .args(["-i", "app.rc", "-O", "coff", "-o"])
            .arg(&obj)
            .status()
            .expect("MinGW windres required");
        assert!(status.success());
        println!("cargo:rustc-link-arg={}", obj.display());
    }
}
