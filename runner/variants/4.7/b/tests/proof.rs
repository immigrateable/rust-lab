use serde_json::json;
use variant::{Settings, read_settings};

fn s(font_size: u32, enabled: bool, offset_ms: i32) -> Settings {
    Settings {
        font_size,
        enabled,
        offset_ms,
    }
}

#[test]
fn versions() {
    assert_eq!(read_settings(&json!(null)), s(24, true, 0));
    assert_eq!(
        read_settings(&json!({"version": 2, "fontSize": 30, "offsetMs": -500})),
        s(30, true, -500)
    );
    assert_eq!(
        read_settings(&json!({"version": 2, "enabled": false})),
        s(24, false, 0)
    );
    assert_eq!(
        read_settings(&json!({"size": 18, "off": true})),
        s(18, false, 0)
    );
    assert_eq!(read_settings(&json!({"size": "big"})), s(24, true, 0));
    assert_eq!(
        read_settings(&json!({"version": 2, "fontSize": -1, "offsetMs": 1e12})),
        s(24, true, 0)
    );
}
