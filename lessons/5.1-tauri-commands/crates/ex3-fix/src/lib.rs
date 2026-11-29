//! 5.1-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then the frontend's arguments don't match.

pub mod commands {
    use std::fs;

    /// JS: invoke('read_shifted', { path, offsetMs }). Reads "ms|text" lines from the file and
    /// moves every time by offsetMs (stopping at 0). Lines without a number keep their text.
    #[tauri::command]
    pub fn read_shifted(path: String, offset: i64) -> Result<String, std::io::Error> {
        let text = fs::read_to_string(&path)?;
        Ok(shift(&text, offset))
    }

    fn shift(text: &str, by: i64) -> String {
        text.lines()
            .map(|l| {
                match l
                    .split_once('|')
                    .and_then(|(ms, t)| Some((ms.trim().parse::<u64>().ok()?, t)))
                {
                    Some((ms, t)) => format!("{}|{t}\n", ms.saturating_add_signed(by)),
                    None => format!("{l}\n"),
                }
            })
            .collect()
    }
}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![commands::read_shifted])
}
