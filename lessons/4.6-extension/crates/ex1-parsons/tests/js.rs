/// Runs `node <script>` in this crate's folder; fails the test with node's output.
pub fn node(script: &str) {
    let out = std::process::Command::new("node")
        .arg(script)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run node: install Node.js 20 or later (see `cargo course doctor`)");
    assert!(
        out.status.success(),
        "{script} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn background_worker() {
    node("tests/background.test.mjs");
}
