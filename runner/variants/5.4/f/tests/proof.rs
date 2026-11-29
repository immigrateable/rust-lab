use variant::{Channel, channel_update};

#[test]
fn channels() {
    let av = ["1.2.0", "1.3.0-beta.1", "1.2.1", "junk", "1.2.2-rc"];
    assert_eq!(channel_update(&av, "1.2.0", Channel::Stable), Some("1.2.1"));
    assert_eq!(
        channel_update(&av, "1.2.0", Channel::Beta),
        Some("1.3.0-beta.1")
    );
    assert_eq!(channel_update(&av, "1.2.1", Channel::Stable), None);
    assert_eq!(
        channel_update(&["1.3.0-beta.1", "1.3.0"], "1.3.0-beta.1", Channel::Stable),
        Some("1.3.0")
    );
    assert_eq!(
        channel_update(&["1.3.0-beta.1", "1.3.0"], "1.3.0-beta.1", Channel::Beta),
        Some("1.3.0")
    );
    assert_eq!(channel_update(&av, "bad", Channel::Beta), None);
}
