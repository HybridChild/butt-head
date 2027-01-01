//! Links the programs with the scripts of `cortex-m-rt` and `defmt`.
//!
//! Never move the arguments to `rustflags` in `.cargo/config.toml`. CI sets `RUSTFLAGS`, which
//! replaces those, and the programs would then link without an error and be empty.

fn main() {
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}
