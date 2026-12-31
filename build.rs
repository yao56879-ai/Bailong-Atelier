use std::{env, path::PathBuf, process::Command};
fn main() {
    for f in [
        "assets/windows.rc",
        "assets/app.manifest",
        "assets/bailong.ico",
    ] {
        println!("cargo:rerun-if-changed={f}");
    }
    let obj = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("pet.o");
    // The resource file is literal ASCII without C macros. Only the small GNU binutils are needed.
    let result = Command::new("windres")
        .args([
            "-J",
            "rc",
            "-O",
            "coff",
            "--preprocessor=more.com",
            "-i",
            r"assets\windows.rc",
            "-o",
        ])
        .arg(&obj)
        .status()
        .expect("windres not found in PATH");
    assert!(
        result.success(),
        "could not compile app icon and Windows manifest"
    );
    println!("cargo:rustc-link-arg={}", obj.display());
}
