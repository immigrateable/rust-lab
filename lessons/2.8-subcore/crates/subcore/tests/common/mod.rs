#![allow(dead_code)]
use subcore::Cue;

pub fn cue(start_ms: u64, end_ms: u64, text: &str) -> Cue {
    Cue {
        start_ms,
        end_ms,
        text: text.to_string(),
    }
}

pub fn parse_err(line: usize, msg: &str) -> subcore::Error {
    subcore::Error::Parse {
        line,
        msg: msg.to_string(),
    }
}
