use variant::split_header;

#[test]
fn splits_title_lang_and_body() {
    let src = "WEBVTT - Pilot\nKind: captions\nLanguage:  en \n\n00:01.000 --> 00:02.000\nHi\n";
    let (h, body) = split_header(src).unwrap();
    assert_eq!(h.title, "Pilot");
    assert_eq!(h.lang, Some("en"));
    assert_eq!(body, "00:01.000 --> 00:02.000\nHi\n");
}

#[test]
fn bare_header() {
    let (h, body) = split_header("WEBVTT").unwrap();
    assert_eq!(h.title, "");
    assert_eq!(h.lang, None);
    assert_eq!(body, "");
    let (h, _) = split_header("WEBVTT -\n\nx").unwrap();
    assert_eq!(h.title, "");
}

#[test]
fn not_vtt() {
    assert!(split_header("1\n00:00:01,000 --> 00:00:02,000\nHi").is_none());
    assert!(split_header("").is_none());
}

#[test]
fn fields_point_into_the_source() {
    let src = String::from("WEBVTT Show\n\nbody");
    let (h, body) = split_header(&src).unwrap();
    let start = src.as_ptr() as usize;
    let end = start + src.len();
    for s in [h.title, body] {
        let p = s.as_ptr() as usize;
        assert!(start <= p && p <= end);
    }
    assert_eq!(h.title, "Show");
}
