//! 3.5-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then too slow.

use std::time::Duration;
use tokio::time::sleep;

/// Takes 100 ms. An empty name is an error.
pub async fn load(name: &str) -> Result<String, String> {
    sleep(Duration::from_millis(100)).await;
    if name.is_empty() {
        Err("empty name".to_string())
    } else {
        Ok(format!("<{name}>"))
    }
}

/// All three, loaded at the same time. The first error comes back.
pub async fn load_three(a: &str, b: &str, c: &str) -> Result<Vec<String>, String> {
    let x = load(a)?;
    let y = load(b).await?;
    let z = load(c).await?;
    Ok(vec![x, y, z])
}
