use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/arther.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon/arther.ico");
    res.set("ProductName", "ARther");
    res.set("FileDescription", "ARther");
    res.set("InternalName", "arther");
    res.set("OriginalFilename", "arther.exe");
    res.set("CompanyName", "ARther");
    res.compile().expect("failed to embed Windows resources");

    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let object = if target_env == "gnu" {
        out.join("resource.o")
    } else {
        out.join("resource.lib")
    };
    println!("cargo:rustc-link-arg-bins={}", object.display());
}
