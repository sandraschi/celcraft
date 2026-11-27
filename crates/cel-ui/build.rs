fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=windows/app.rc");
    println!("cargo:rerun-if-changed=windows/app.ico");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        let compiled = embed_resource::compile("windows/app.rc", embed_resource::NONE);
        if let Err(err) = compiled.manifest_required() {
            eprintln!("cel-ui: failed to embed the common-controls manifest: {err}");
            std::process::exit(1);
        }
    }
}
