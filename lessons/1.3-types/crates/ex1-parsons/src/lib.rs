//! 1.3-ex1 · Parsons problem
//!
//! Put these lines inside `status` in the right order and fill the blank (`___`).
//!
//! ```text
//!         Mode::Live { lag_ms } if *lag_ms > 8000 => format!("live (lagging {lag_ms} ms)"),
//!     }
//!         Mode::Off => "off".to_string(),
//!     match mode {
//!         Mode::Ahead { offset_ms } => format!("ahead ({offset_ms:+} ms)"),
//!         Mode::Live { ___ } => "live".to_string(),
//! ```

/// Dubbing mode shown in the toolbar.
pub enum Mode {
    Off,
    Ahead { offset_ms: i64 },
    Live { lag_ms: u32 },
}

/// Toolbar text for a mode.
pub fn status(mode: &Mode) -> String {
    todo!("arrange the arms above for mode #{}", mode_number(mode))
}

fn mode_number(mode: &Mode) -> u8 {
    match mode {
        Mode::Off => 0,
        Mode::Ahead { .. } => 1,
        Mode::Live { .. } => 2,
    }
}
