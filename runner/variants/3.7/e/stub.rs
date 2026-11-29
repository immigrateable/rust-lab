//! Prove 3.7 (variant e)

/// Sum of the Ok values. Each Err: `error!(item = %name, error = %e, "load failed")`.
/// At the end: `info!(loaded, failed, "finished")`.
pub fn load_all(items: &[&str], load: impl Fn(&str) -> Result<usize, String>) -> usize {
    let _ = load;
    todo!("{items:?}")
}
