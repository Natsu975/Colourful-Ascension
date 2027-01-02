//! L'icona dell'exe: grafica/icona.res.
fn main() {
    println!("cargo::rerun-if-changed=grafica/icona.res");
    println!("cargo::rustc-link-arg-bins={}/grafica/icona.res", std::env::var("CARGO_MANIFEST_DIR").unwrap());
}
