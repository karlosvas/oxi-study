fn main() {
    slint_build::compile("ui/app.slint").expect("error compilando la UI Slint");
    println!("cargo:rerun-if-changed=ui");
}
