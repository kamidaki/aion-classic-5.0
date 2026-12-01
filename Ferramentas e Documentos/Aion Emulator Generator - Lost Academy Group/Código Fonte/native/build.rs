fn main() {
    println!("cargo:rerun-if-changed=csrc/eg_native.c");
    println!("cargo:rerun-if-changed=csrc/eg_native.h");

    cc::Build::new()
        .file("csrc/eg_native.c")
        .include("csrc")
        .warnings(true)
        .compile("eg_native_c");
}
