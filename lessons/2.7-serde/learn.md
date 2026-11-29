# 2.7 serde and JSON

**TL;DR:** serde turns Rust types into data formats and back. Derive `Serialize` and `Deserialize` on your types, then `serde_json::to_string` and `serde_json::from_str` do JSON. Attributes adjust the mapping: `rename_all`, `rename`, `default`, `skip`, `skip_serializing_if`, `tag`. Parsing returns a `Result`, so bad input is an error value, never a crash. You'll use this every time Rust talks to JavaScript.

## The idea

| JavaScript | Rust |
| --- | --- |
| `JSON.stringify(cue)` | `serde_json::to_string(&cue)?` (needs `#[derive(Serialize)]`) |
| `JSON.parse(text)` gives any shape | `serde_json::from_str::<Cue>(text)?` checks the shape: missing field or wrong type is an Err |
| `{ startMs }` keys | `#[serde(rename_all = "camelCase")]` maps `start_ms` to `startMs` |
| `undefined` keys left out | `Option<T>` with `#[serde(skip_serializing_if = "Option::is_none")]` |
| `obj.x ?? default` | `#[serde(default)]` |
| `switch (msg.type)` | `#[serde(tag = "type")] enum Msg { ... }` |
| Any JSON | `serde_json::Value` |

Cargo.toml:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

## Worked example

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
}

let cue = Cue { start_ms: 1_000, end_ms: 2_000, text: "Hi".into(), speaker: None };
let json = serde_json::to_string(&cue).unwrap();
assert_eq!(json, r#"{"startMs":1000,"endMs":2000,"text":"Hi"}"#);

let back: Cue = serde_json::from_str(&json).unwrap();
assert_eq!(back, cue);

// A wrong shape is an Err, with a message that says where.
let err = serde_json::from_str::<Cue>(r#"{"startMs":"soon"}"#).unwrap_err();
println!("{err}"); // invalid type: string "soon", expected u64 at line 1 column 17
```

Every field's type must implement the trait too: a `Vec<Cue>` field needs `Cue` to derive it. Fields the JSON has but the struct doesn't are ignored by default.

<!-- second-example -->
```rust
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Tagged enum: the "type" field picks the variant.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
    Cue { text: String },
    Pause { ms: u64 },
}

let events: Vec<Event> = serde_json::from_str(
    r#"[{"type":"cue","text":"Hi"},{"type":"pause","ms":500}]"#,
).unwrap();
assert_eq!(events[1], Event::Pause { ms: 500 });

// Unknown shape: walk a Value.
let v: Value = serde_json::from_str(r#"{"meta":{"lang":"en"},"cues":[1,2]}"#).unwrap();
assert_eq!(v["meta"]["lang"].as_str(), Some("en"));
assert_eq!(v["cues"].as_array().map(|a| a.len()), Some(2));
assert!(v["missing"].is_null()); // indexing never panics

// Your own conversion for one field: a module with serialize and deserialize.
mod secs {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(ms: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(*ms as f64 / 1000.0)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        Ok((f64::deserialize(d)? * 1000.0).round() as u64)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Clip {
    #[serde(with = "secs")]
    pub start_ms: u64, // JSON: "start_ms": 1.5
}
```
