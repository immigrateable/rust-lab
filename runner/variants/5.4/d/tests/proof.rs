use serde_json::json;
use variant::{Artifact, manifest};

#[test]
fn builds() {
    let arts = [
        Artifact {
            platform: "darwin-aarch64",
            file: "a.tar.gz",
            signature: "s1",
        },
        Artifact {
            platform: "windows-x86_64",
            file: "b.zip",
            signature: "s2",
        },
    ];
    assert_eq!(
        manifest(
            "1.3.0",
            "notes",
            "2026-11-29T00:00:00Z",
            "https://dl.example/subdesk/",
            &arts
        ),
        Ok(json!({
            "version": "1.3.0", "notes": "notes", "pub_date": "2026-11-29T00:00:00Z",
            "platforms": {
                "darwin-aarch64": {"signature": "s1", "url": "https://dl.example/subdesk/1.3.0/a.tar.gz"},
                "windows-x86_64": {"signature": "s2", "url": "https://dl.example/subdesk/1.3.0/b.zip"}
            }
        }))
    );
    let dup = [
        Artifact {
            platform: "x",
            file: "a",
            signature: "s",
        },
        Artifact {
            platform: "x",
            file: "b",
            signature: "s",
        },
    ];
    assert_eq!(
        manifest("1", "", "", "b", &dup),
        Err("duplicate platform x".to_string())
    );
    let unsigned = [Artifact {
        platform: "y",
        file: "a",
        signature: "",
    }];
    assert_eq!(
        manifest("1", "", "", "b", &unsigned),
        Err("unsigned y".to_string())
    );
}
