use variant::{Cue, Matcher};

fn cue(text: &str) -> Cue {
    Cue {
        text: text.to_string(),
    }
}

#[test]
fn find_outlives_matcher_and_query() {
    let cues = [cue("Hello there"), cue("bye"), cue("HELLO again")];
    let hits = {
        let q = String::from("hello");
        let m = Matcher::new(&q);
        m.find(&cues)
    };
    let texts: Vec<&str> = hits.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["Hello there", "HELLO again"]);
    assert!(Matcher::new("zz").find(&cues).is_empty());
}

#[test]
fn highlight_cuts_the_text() {
    let text = String::from("say hi to Ana, hi");
    let parts = {
        let q = String::from("hi");
        Matcher::new(&q).highlight(&text)
    };
    assert_eq!(parts, Some(("say ", "hi", " to Ana, hi")));
    assert_eq!(Matcher::new("say").highlight("say"), Some(("", "say", "")));
    assert_eq!(Matcher::new("Hi").highlight("hi"), None);
}
