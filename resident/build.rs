//! The port's version and the build date, from tools/build.sh.
fn main() {
    for (name, default) in [("HARPER_PORT_VERSION", "0.0"), ("HARPER_BUILD_DATE", "1.1.2026")] {
        let value = std::env::var(name).unwrap_or_else(|_| default.into());
        println!("cargo:rustc-env={name}={value}");
        println!("cargo:rerun-if-env-changed={name}");
    }
}
