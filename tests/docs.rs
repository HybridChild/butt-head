//! Compiles every `rust` block of `README.md` and `docs/FEATURES.md`. The blocks leave out what
//! a reader can fill in, such as the function that reads the clock, so each is compiled as the
//! body of a function in a crate that supplies those names.

use std::{env, fs, path::Path, process::Command};

/// The functions and types the blocks use without defining them. A block that defines one of
/// them shadows it.
const PRELUDE: &str = r#"
#![allow(unused)]
use butt_head::*;

static CONFIG: Config = Config::new();

struct Pin;
impl Pin {
    fn is_low(&self) -> bool { false }
    async fn wait_for_low(&mut self) {}
    async fn wait_for_high(&mut self) {}
}

struct Changes;
impl Changes {
    fn enqueue(&mut self, change: (bool, u64)) -> Result<(), (bool, u64)> { Ok(()) }
    fn dequeue(&mut self) -> Option<(bool, u64)> { None }
}

struct Duration;
impl Duration {
    fn from_millis(ms: u64) -> Self { Duration }
}
async fn with_timeout<F: Future>(timeout: Duration, future: F) -> Result<F::Output, ()> { Ok(future.await) }

fn millis() -> u64 { 0 }
fn sleep_ms(ms: u32) {}
fn sleep_until_change(pressed: bool) {}
fn sleep_until_change_or(pressed: bool, ms: u32) -> bool { false }

fn led_on() {}
fn led_off() {}
fn next_track() {}
fn previous_track() {}
fn power_off() {}
fn factory_reset() {}
fn toggle_lamp() {}
fn select_input(index: usize) {}
fn clicked(button: usize) {}
fn held(button: usize) {}
fn both_clicked() {}
"#;

const VARIABLES: &str = "
    let mut pin = Pin;
    let pins = [Pin, Pin, Pin];
    let mut pressed = false;
    let mut changes = Changes;
    let mut button = ButtHead::new(&CONFIG);
    let result = button.update(pressed, 0);
    let (mut volume, mut brightness) = (0, 0);
    let mut readings = 0u8;
    let mut seen_up = false;
";

/// Variables of the block about combinations, in which `pressed` is an array.
const COMBINATION: &str = "
    let (this, other, now) = (0, 1, 0u64);
    let mut buttons = [const { ButtHead::new(&CONFIG) }; 2];
    let pressed = [false; 2];
    let mut pressed_at = [None; 2];
    let mut together = false;
";

/// The contents of the `rust` blocks in `markdown`, each with the line it starts on.
fn rust_blocks(markdown: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut lines = markdown.lines().enumerate();
    while let Some((number, line)) = lines.next() {
        if line == "```rust" {
            let body: Vec<_> = lines
                .by_ref()
                .map(|(_, line)| line)
                .take_while(|line| *line != "```")
                .collect();
            blocks.push((number + 2, body.join("\n")));
        }
    }
    blocks
}

#[test]
fn every_rust_block_compiles() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut source = PRELUDE.to_string();
    for (file, name) in [("README.md", "readme"), ("docs/FEATURES.md", "features")] {
        let blocks = rust_blocks(&fs::read_to_string(root.join(file)).unwrap());
        assert!(!blocks.is_empty(), "no rust blocks in {file}");
        for (line, block) in blocks {
            let variables = if block.contains("pressed[this]") {
                COMBINATION
            } else {
                VARIABLES
            };
            source += &format!("\nasync fn {name}_line_{line}() {{{variables}{block}\n;}}\n");
        }
    }

    let package = Path::new(env!("CARGO_TARGET_TMPDIR")).join("docs");
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("lib.rs"), source).unwrap();
    fs::write(
        package.join("Cargo.toml"),
        format!(
            "[package]\nname = \"docs\"\nedition = \"2024\"\n\n[lib]\npath = \"lib.rs\"\n\n[dependencies]\nbutt-head = {{ path = {root:?} }}\n\n[workspace]\n"
        ),
    )
    .unwrap();

    let output = Command::new(env::var_os("CARGO").unwrap())
        .args(["check", "--quiet", "--offline", "--target-dir"])
        .arg(package.join("target"))
        .current_dir(&package)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "a block does not compile; its function is named after the line it starts on\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
