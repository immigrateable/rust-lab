//! 1.3-ex5 · Write from spec: a dub job state machine
//!
//! Write, with `#[derive(Debug, PartialEq)]` on both enums:
//!
//! `pub enum Job`: `Queued`, `Translating { attempt: u8 }`, `Speaking { text: String }`,
//! `Done { audio_ms: u64 }`, `Failed { reason: String }`.
//!
//! `pub enum Step`: `Start`, `TranslateOk(String)`, `TranslateErr`, `SpeakOk(u64)`.
//!
//! `pub fn advance(job: Job, step: Step) -> Job` with these rules:
//! - Queued + Start: Translating, attempt 1.
//! - Translating + TranslateOk(text): Speaking that text.
//! - Translating + TranslateErr: attempt + 1 if attempt < 3, otherwise
//!   Failed with reason "translation failed 3 times".
//! - Speaking + SpeakOk(ms): Done with audio_ms = ms.
//! - Done and Failed never change.
//! - Any other pair: Failed with reason "unexpected step".
//!
//! No `_ =>` catch-all arm: list the cases.
