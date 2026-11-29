# 5.4 Packaging and updates

**TL;DR:** `cargo tauri build` turns your app into installers for the current OS, driven by `tauri.conf.json` (name, version, identifier, icons, bundle targets). Shipping updates uses the updater plugin: the app fetches a small JSON manifest, compares versions, picks the entry for its platform, downloads it, and installs it only if its signature matches your public key. Most bugs here are data bugs, so check configs and manifests with Rust tests.

## The idea

| Web | Desktop (Tauri) |
| --- | --- |
| deploy = upload | build per OS: .dmg/.app, .msi/.exe, .deb/.AppImage |
| users always get the latest | the app checks for updates and asks to install |
| `package.json` version | `tauri.conf.json` `version` (and Cargo.toml) |
| HTTPS proves the server | a signature proves the bundle came from you |

```json
{
  "productName": "SubDesk",
  "version": "1.2.0",
  "identifier": "com.multiaki.subdesk",
  "build": { "frontendDist": "../dist" },
  "app": { "windows": [{ "title": "SubDesk", "width": 1000, "height": 700 }] },
  "bundle": { "active": true, "targets": ["dmg", "msi", "appimage"], "icon": ["icons/icon.png"] },
  "plugins": {
    "updater": {
      "pubkey": "dW50cnVzdGVkIGNvbW1lbnQ6...",
      "endpoints": ["https://rust.multiaki.com/subdesk/latest.json"]
    }
  }
}
```

An update manifest (`latest.json`):

```json
{
  "version": "1.3.0",
  "notes": "Faster loading, VTT styles",
  "pub_date": "2026-11-29T12:00:00Z",
  "platforms": {
    "darwin-aarch64": { "signature": "...", "url": "https://.../SubDesk_1.3.0_aarch64.app.tar.gz" },
    "windows-x86_64": { "signature": "...", "url": "https://.../SubDesk_1.3.0_x64-setup.nsis.zip" }
  }
}
```

## Worked example

```rust
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct Manifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    pub platforms: HashMap<String, Platform>,
}

#[derive(Deserialize)]
pub struct Platform {
    pub signature: String,
    pub url: String,
}

/// "1.10.2" -> (1, 10, 2); None for anything else.
pub fn parse(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.split('.').map(|p| p.parse::<u64>().ok());
    let t = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(t)
}

/// The download for this platform when the manifest is newer than `current`.
pub fn update_for<'a>(m: &'a Manifest, current: &str, platform: &str) -> Option<&'a Platform> {
    let (new, cur) = (parse(&m.version)?, parse(current)?);
    if new <= cur {
        return None;
    }
    m.platforms.get(platform).filter(|p| !p.signature.is_empty())
}
```

In the app, the updater plugin does this for you (`app.updater()?.check().await?`). Knowing what it checks helps you write manifests that work and test them before release.

<!-- second-example -->
Checking the config in a test, so a typo fails CI instead of a release:

```rust
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Conf {
    product_name: String,
    version: String,
    identifier: String,
    build: serde_json::Value,
    app: serde_json::Value,
    bundle: serde_json::Value,
    #[serde(default)]
    plugins: serde_json::Value,
}

#[test]
fn config_is_sane() {
    let text = std::fs::read_to_string("tauri.conf.json").unwrap();
    let c: Conf = serde_json::from_str(&text).expect("tauri.conf.json: unknown or missing keys");
    assert!(c.identifier.split('.').count() >= 3, "use reverse-DNS: com.you.app");
    assert!(parse(&c.version).is_some());
    assert!(!c.product_name.is_empty());
}
```
