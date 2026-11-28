use err_anyhow::volume_setting;

#[test]
fn reads_volume() {
    assert_eq!(volume_setting("speed=1\nvolume=80\n").ok(), Some(80));
}

#[test]
fn bad_value_has_context() {
    let e = volume_setting("volume=loud").unwrap_err();
    assert_eq!(
        format!("{e:#}"),
        "volume setting \"loud\": invalid digit found in string"
    );
}

#[test]
fn missing_and_too_loud() {
    assert_eq!(
        volume_setting("speed=2").unwrap_err().to_string(),
        "no volume setting"
    );
    assert_eq!(
        volume_setting("volume=150").unwrap_err().to_string(),
        "volume 150 is above 100"
    );
}
