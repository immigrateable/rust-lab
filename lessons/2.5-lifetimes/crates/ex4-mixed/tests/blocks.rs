use life_mixed::{longest_line, parse_blocks};

const SRT: &str = "1
00:00:01,000 --> 00:00:02,000
Hello.
 How are you? 

2
00:00:03,000 --> 00:00:04,000
Fine.



3
00:00:05,000 --> 00:00:06,000
Me too, me too
";

#[test]
fn parses_blocks() {
    let blocks = parse_blocks(SRT).unwrap();
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0].index, 1);
    assert_eq!(blocks[0].timing, "00:00:01,000 --> 00:00:02,000");
    assert_eq!(blocks[0].lines, ["Hello.", "How are you?"]);
    assert_eq!(blocks[2].index, 3);
    assert_eq!(blocks[2].lines, ["Me too, me too"]);
    assert!(parse_blocks("").unwrap().is_empty());
}

#[test]
fn reports_the_first_bad_block() {
    let bad_index = "1\n00:00 --> 00:01\nhi\n\nx\n00:02 --> 00:03\nyo\n";
    assert_eq!(
        parse_blocks(bad_index).err().as_deref(),
        Some("block 2: bad index")
    );
    assert_eq!(
        parse_blocks("1\n00:00 - 00:01\nhi\n").err().as_deref(),
        Some("block 1: bad timing")
    );
    assert_eq!(
        parse_blocks("1\n00:00 --> 00:01\n").err().as_deref(),
        Some("block 1: no text")
    );
    assert_eq!(
        parse_blocks("1\n00:00 --> 00:01\nhi\n\n7\n")
            .err()
            .as_deref(),
        Some("block 2: bad timing")
    );
}

#[test]
fn longest_line_outlives_the_blocks() {
    let src = String::from(SRT);
    let longest = {
        let blocks = parse_blocks(&src).unwrap();
        longest_line(&blocks)
    };
    assert_eq!(longest, Some("Me too, me too"));
}

#[test]
fn longest_line_tie_and_empty() {
    let blocks = parse_blocks("1\n0 --> 1\nabc\nxyz\n").unwrap();
    assert_eq!(longest_line(&blocks), Some("abc"));
    assert_eq!(longest_line(&[]), None);
}
