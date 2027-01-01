//! Links the program with the script of `cortex-m-rt`.
//!
//! Never move the argument to `rustflags` in `.cargo/config.toml`. CI sets `RUSTFLAGS`, which
//! replaces those, and the program would then link without an error and be empty.

fn main() {
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
}
