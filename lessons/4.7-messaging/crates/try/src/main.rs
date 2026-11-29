// Try 4.7: run it (`course try`). It runs a small content script in Node with a
// stand-in chrome.storage and prints what the script saw.

const SCRIPT: &str = r#"
const chrome = { storage: { local: { get: async () => ({ settings: { fontSize: 30 } }) } } };
function fontSize() {
  const stored = chrome.storage.local.get('settings');
  return stored.settings?.fontSize;
}
const size = fontSize();
if (size !== 30) { console.error('fontSize() gave ' + size + ', expected 30'); process.exit(1); }
"#;

fn main() {
    let status = std::process::Command::new("node")
        .args(["-e", SCRIPT])
        .status()
        .expect("node is installed");
    assert!(
        status.success(),
        "the script read settings before they arrived"
    );
}
