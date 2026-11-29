//! Prove 4.7 (variant a)

/// `{"type":"ping"}` gives "pong"; `{"type":"echo","text":T}` gives T;
/// `{"type":"add","a":X,"b":Y}` (integers) gives the sum as text. Anything else: Err with
/// serde's message.
pub fn route(json: &str) -> Result<String, String> {
    todo!("{json}")
}
