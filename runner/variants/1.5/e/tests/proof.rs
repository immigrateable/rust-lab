use variant::{Settings, load};

#[test]
fn loads() {
    let s = load("speed=150\n\nvolume=80\ntheme=dark").ok();
    assert_eq!(
        s,
        Some(Settings {
            volume: 80,
            speed: 150
        })
    );
}

#[test]
fn missing() {
    assert_eq!(load("speed=100").unwrap_err().to_string(), "missing volume");
    assert_eq!(load("volume=1").unwrap_err().to_string(), "missing speed");
}

#[test]
fn bad_value_has_context() {
    let e = load("volume=80\nspeed=fast").unwrap_err();
    assert_eq!(
        format!("{e:#}"),
        "line 2 \"speed=fast\": invalid digit found in string"
    );
    let e = load("volume=300").unwrap_err();
    assert_eq!(
        format!("{e:#}"),
        "line 1 \"volume=300\": number too large to fit in target type"
    );
}
