//! Prove 3.1 (variant e)

mod time {
    /// "MM:SS" to milliseconds.
    pub fn parse_ms(s: &str) -> Option<u64> {
        let (m, sec) = s.split_once(':')?;
        Some((m.parse::<u64>().ok()? * 60 + sec.parse::<u64>().ok()?) * 1_000)
    }
}

mod cue {
    #[derive(Debug, PartialEq)]
    pub struct Cue {
        pub ms: u64,
        pub text: String,
    }

    impl Cue {
        /// A cue at "MM:SS".
        pub fn at(time: &str, text: &str) -> Option<Cue> {
            Some(Cue {
                ms: crate::time::parse_ms(time)?,
                text: text.to_string(),
            })
        }
    }
}

// Make `variant::Cue`, `variant::time::parse_ms` and `variant::prelude::*` work.
