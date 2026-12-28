fn main() {
    println!("cargo:rerun-if-changed=src/abi.c");
    cc::Build::new().file("src/abi.c").compile("abi");
}
