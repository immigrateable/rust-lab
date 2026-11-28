//! `course`: the RustDub learner CLI. Run `course help` for commands.

mod catalog;
mod check;
mod commands;
mod date;
mod progress;
mod quiz;

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(root) = find_root() else {
        eprintln!("No course.toml found. Run `course` inside the course repo.");
        return ExitCode::FAILURE;
    };
    let cat = match catalog::load(&root) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Course content error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut prog = progress::Progress::load(&root);
    let result = commands::run(&args, &root, &cat, &mut prog);
    if let Err(e) = prog.save(&root) {
        eprintln!("Could not save progress: {e}");
        return ExitCode::FAILURE;
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn find_root() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if dir.join("course.toml").is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}
