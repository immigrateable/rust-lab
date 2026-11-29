use variant::{Cue, parse_lines};

#[test]
fn keeps_good_reports_bad() {
    let input = "{\"ms\":1,\"text\":\"a\"}\n\n{\"ms\":\"x\",\"text\":\"b\"}\nnot json\n  \n{\"text\":\"c\",\"ms\":3}\n";
    let (cues, errors) = parse_lines(input);
    assert_eq!(
        cues,
        [
            Cue {
                ms: 1,
                text: "a".into()
            },
            Cue {
                ms: 3,
                text: "c".into()
            }
        ]
    );
    let lines: Vec<usize> = errors.iter().map(|e| e.line).collect();
    assert_eq!(lines, [3, 4]);
    assert!(errors[0].error.is_data(), "{}", errors[0].error);
    assert!(errors[1].error.is_syntax(), "{}", errors[1].error);
}

#[test]
fn empty_input() {
    let (cues, errors) = parse_lines("");
    assert!(cues.is_empty() && errors.is_empty());
}

#[test]
fn windows_line_endings() {
    let (cues, errors) = parse_lines("{\"ms\":1,\"text\":\"a\"}\r\n{\"ms\":2,\"text\":\"b\"}\r\n");
    assert_eq!(cues.len(), 2);
    assert!(errors.is_empty());
}
