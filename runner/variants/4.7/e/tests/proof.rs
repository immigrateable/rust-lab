use serde_json::{Value, json};
use variant::changes;

fn obj(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

#[test]
fn diffs() {
    let old = obj(json!({"fontSize": 24, "enabled": true, "gone": 1}));
    let new = obj(json!({"fontSize": 30, "enabled": true, "added": [1]}));
    assert_eq!(
        Value::Object(changes(&old, &new)),
        json!({
            "fontSize": {"oldValue": 24, "newValue": 30},
            "gone": {"oldValue": 1},
            "added": {"newValue": [1]}
        })
    );
    assert!(changes(&old, &old).is_empty());
}
