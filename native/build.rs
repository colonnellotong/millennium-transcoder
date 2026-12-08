fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let icon = manifest.join("../assets/app.ico").canonicalize().unwrap();
        let source = std::fs::read_to_string("resources/app.rc").unwrap()
            .replace("../../assets/app.ico", &icon.to_string_lossy().replace('\\', "/"));
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("app.rc");
        std::fs::write(&output, source).unwrap();
        println!("cargo:rerun-if-changed=resources/app.rc");
        println!("cargo:rerun-if-changed=../assets/app.ico");
        embed_resource::compile(&output, embed_resource::NONE)
            .manifest_required().expect("compile Windows application resources");
    }
}
