use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Conf {
    product_name: String,
    version: String,
    identifier: String,
    build: serde_json::Value,
    app: serde_json::Value,
    bundle: Bundle,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bundle {
    active: bool,
    targets: Vec<String>,
    icon: Vec<String>,
}

#[test]
fn config() {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json")).unwrap();
    let c: Conf = serde_json::from_str(&text).unwrap_or_else(|e| panic!("tauri.conf.json: {e}"));
    assert_eq!(
        (
            c.product_name.as_str(),
            c.version.as_str(),
            c.identifier.as_str()
        ),
        ("SubDesk", "1.0.0", "com.multiaki.subdesk")
    );
    assert!(c.bundle.active);
    assert_eq!(c.bundle.targets, ["dmg", "msi"]);
    assert_eq!(c.bundle.icon, ["icons/icon.png"]);
    let _ = (c.build, c.app);
}
