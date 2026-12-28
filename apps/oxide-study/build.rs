fn main() {
    slint_build::compile("ui/app.slint").expect("error compilando la UI Slint");
    println!("cargo:rerun-if-changed=ui");

    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let file = std::path::Path::new(&manifest).join("../../cloud/url.txt");
    println!("cargo:rerun-if-changed={}", file.display());
    println!("cargo:rerun-if-env-changed=OXIDE_STUDY_CLOUD_URL");
    let url = std::env::var("OXIDE_STUDY_CLOUD_URL").ok().or_else(|| std::fs::read_to_string(&file).ok()).unwrap_or_default();
    println!("cargo:rustc-env=OXIDE_STUDY_CLOUD_URL={}", url.trim());
}
