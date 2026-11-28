//! Prove 1.6 (variant b)

pub mod text {
    fn clean(s: &str) -> &str {
        s.trim().trim_start_matches("- ")
    }

    pub mod srt {
        /// One SRT text line, cleaned.
        pub fn line(s: &str) -> &str {
            super::clean(s)
        }
    }
}

pub mod vtt {
    /// One VTT cue text, cleaned and wrapped in <v> if a speaker is given.
    pub fn cue(speaker: &str, s: &str) -> String {
        format!("<v {speaker}>{}", crate::text::clean(s))
    }
}
