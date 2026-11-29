use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Listener;

const SRT: &str =
    "1\n00:00:01,000 --> 00:00:02,500\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nBye\n";

fn temp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-subdesk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn record(t: &testkit::tauri::TestApp) -> Arc<Mutex<Vec<Value>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s = Arc::clone(&seen);
    t.app.listen_any("doc-changed", move |e| {
        s.lock()
            .unwrap()
            .push(serde_json::from_str(e.payload()).unwrap())
    });
    seen
}

fn texts(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|c| c["text"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn edit_shift_undo_save() {
    let d = temp_dir("flow");
    let src = d.join("film.srt");
    std::fs::write(&src, SRT).unwrap();
    let path = src.display().to_string();
    let t = testkit::tauri::app(subdesk::setup);
    let seen = record(&t);

    let cues = t.invoke("open", json!({"path": path})).unwrap();
    assert_eq!(
        cues[0],
        json!({"startMs": 1000, "endMs": 2500, "text": "Hello"})
    );
    assert_eq!(
        t.invoke("summary", json!({})),
        Ok(json!({"path": path, "count": 2, "dirty": false}))
    );

    let cues = t
        .invoke("edit_text", json!({"index": 1, "text": "Goodbye"}))
        .unwrap();
    assert_eq!(texts(&cues), ["Hello", "Goodbye"]);
    assert_eq!(
        t.invoke("edit_text", json!({"index": 9, "text": "x"})),
        Err(json!("no cue 9"))
    );
    let cues = t.invoke("shift", json!({"ms": -1500})).unwrap();
    assert_eq!(cues[0]["startMs"], 0);
    assert_eq!(cues[1]["startMs"], 1500);
    let cues = t.invoke("undo", json!({})).unwrap();
    assert_eq!(cues[1]["startMs"], 3000);
    assert_eq!(
        t.invoke("summary", json!({})).unwrap().get("dirty"),
        Some(&json!(true))
    );

    let vtt = d.join("film.vtt").display().to_string();
    assert_eq!(t.invoke("save", json!({"path": vtt})), Ok(json!(vtt)));
    assert_eq!(
        std::fs::read_to_string(&vtt).unwrap(),
        "WEBVTT\n\n00:00:01.000 --> 00:00:02.500\nHello\n\n00:00:03.000 --> 00:00:04.000\nGoodbye\n"
    );
    assert_eq!(
        t.invoke("summary", json!({})),
        Ok(json!({"path": vtt, "count": 2, "dirty": false}))
    );
    assert_eq!(t.invoke("save", json!({"format": "srt"})), Ok(json!(vtt)));
    assert!(
        std::fs::read_to_string(&vtt)
            .unwrap()
            .starts_with("1\n00:00:01,000")
    );

    assert_eq!(
        t.invoke("undo", json!({}))
            .unwrap()
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert_eq!(t.invoke("undo", json!({})), Err(json!("nothing to undo")));

    let counts: Vec<bool> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| s["dirty"].as_bool().unwrap())
        .collect();
    assert_eq!(
        counts,
        [false, true, true, true, false, false, true],
        "one doc-changed per change, none for failures"
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn errors() {
    let d = temp_dir("errors");
    let t = testkit::tauri::app(subdesk::setup);
    let seen = record(&t);
    assert_eq!(
        t.invoke("save", json!({})),
        Err(json!("no file to save to"))
    );
    assert_eq!(t.invoke("undo", json!({})), Err(json!("nothing to undo")));
    let missing = d.join("none.srt").display().to_string();
    let e = t.invoke("open", json!({"path": missing})).unwrap_err();
    assert!(
        e.as_str().unwrap().starts_with(&format!("{missing}: ")),
        "{e}"
    );
    let bad = d.join("bad.srt");
    std::fs::write(&bad, "1\nnope\nx\n").unwrap();
    assert_eq!(
        t.invoke("open", json!({"path": bad.display().to_string()})),
        Err(json!("line 2: bad timing"))
    );
    assert_eq!(t.invoke("cues", json!({})), Ok(json!([])));
    let out = d.join("x.ass").display().to_string();
    assert_eq!(
        t.invoke("save", json!({"path": out})),
        Err(json!("unknown format `ass`"))
    );
    assert!(seen.lock().unwrap().is_empty());
    std::fs::remove_dir_all(d).unwrap();
}
