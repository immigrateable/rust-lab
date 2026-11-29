use ext_mixed::problems;

#[test]
fn clean_manifest() {
    let ok = r#"{"manifest_version":3,"name":"RustDub","version":"1.0.65535.0",
      "background":{"service_worker":"b.js"},"content_scripts":[{"matches":["https://x/*"],"js":["c.js"]}]}"#;
    assert!(problems(ok).is_empty(), "{:?}", problems(ok));
}

#[test]
fn every_problem_in_order() {
    let bad = r#"{"manifest_version":2,"version":"01.2","background":{"scripts":["b.js"]},
      "content_scripts":[{"matches":["https://x/*"]},{"js":["c.js"]},{"matches":[]}]}"#;
    assert_eq!(
        problems(bad),
        [
            "manifest_version must be 3",
            "name is missing",
            "bad version",
            "background.scripts is MV2; use service_worker",
            "content script 1 has no matches",
            "content script 2 has no matches",
        ]
    );
}

#[test]
fn versions_and_json() {
    for v in ["1", "0.1", "1.2.3.4"] {
        assert!(
            problems(&format!(
                r#"{{"manifest_version":3,"name":"x","version":"{v}"}}"#
            ))
            .is_empty(),
            "{v}"
        );
    }
    for v in ["", "1.2.3.4.5", "1..2", "65536", "1.a", "-1", "1.00"] {
        assert_eq!(
            problems(&format!(
                r#"{{"manifest_version":3,"name":"x","version":"{v}"}}"#
            )),
            ["bad version"],
            "{v}"
        );
    }
    let p = problems("{nope");
    assert_eq!(p.len(), 1);
    assert!(p[0].starts_with("not JSON: "), "{p:?}");
}
