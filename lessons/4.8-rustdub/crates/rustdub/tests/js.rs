//! Builds the real wasm package for Node, then runs background.js and content.js against it.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(cmd: &mut Command, what: &str) {
    let out = cmd.output().unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(
        out.status.success(),
        "{what} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `rustdub.js` for Node (wasm-bindgen --target nodejs), built from this crate.
fn node_package() -> PathBuf {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::temp_dir().join(format!("rustdub-wasm-target-{}", std::process::id()));
    run(
        Command::new(env!("CARGO"))
            .args([
                "build",
                "--lib",
                "--target",
                "wasm32-unknown-unknown",
                "-p",
                "rustdub",
            ])
            .env("CARGO_TARGET_DIR", &target)
            .current_dir(crate_dir),
        "cargo build --target wasm32-unknown-unknown",
    );
    let out = target.join("node-pkg");
    run(
        Command::new("wasm-bindgen")
            .args(["--target", "nodejs", "--out-dir"])
            .arg(&out)
            .arg(target.join("wasm32-unknown-unknown/debug/rustdub.wasm")),
        "wasm-bindgen (cargo install wasm-bindgen-cli --version 0.2.130 --locked)",
    );
    out.join("rustdub.js")
}

#[test]
fn extension_scripts_in_node() {
    let pkg = node_package();
    run(
        Command::new("node")
            .arg("tests/extension.test.mjs")
            .arg(&pkg)
            .current_dir(env!("CARGO_MANIFEST_DIR")),
        "node tests/extension.test.mjs",
    );
}
