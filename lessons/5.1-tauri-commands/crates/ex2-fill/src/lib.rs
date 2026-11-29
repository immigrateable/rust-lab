//! 5.1-ex2 · Fill the gap: a command with an error
//!
//! This doesn't compile until you fill in the three `___`.

pub mod commands {
    /// JS: invoke('shift_lines', { text, offsetMs }). Lines look like "1000|Hello"; each time
    /// moves by offsetMs, stopping at 0. A line without a number before "|" is an error
    /// "line N: bad time" (N from 1).
    #[tauri::___]
    pub fn shift_lines(text: String, offset_ms: i64) -> Result<String, ___> {
        let mut out = String::new();
        for (i, line) in text.lines().enumerate() {
            let (ms, rest) = line.split_once('|').ok_or(format!("line {}: bad time", i + 1))?;
            let ms: u64 = ms.trim().parse().map_err(|_| format!("line {}: bad time", i + 1))?;
            out.push_str(&format!("{}|{rest}\n", ms.saturating_add_signed(offset_ms)));
        }
        Ok(out)
    }
}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![___])
}
