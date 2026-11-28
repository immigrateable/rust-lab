//! Terminal questions: multiple choice and free lines.

use crate::catalog::Question;
use std::io::{self, BufRead, Write};

/// Reads one trimmed line. `None` on end of input.
pub fn line(prompt: &str) -> Option<String> {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    match io::stdin().lock().read_line(&mut s) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(s.trim().to_string()),
    }
}

/// Asks a multiple-choice question. `None` means skipped.
pub fn ask(q: &Question) -> Option<bool> {
    println!("\n{}", q.q);
    if !q.code.is_empty() {
        println!();
        for l in q.code.lines() {
            println!("    {l}");
        }
    }
    for (i, o) in q.options.iter().enumerate() {
        println!("  {}) {o}", i + 1);
    }
    loop {
        let ans = line("Answer (number, or s to skip): ")?;
        if ans.eq_ignore_ascii_case("s") {
            return None;
        }
        match ans.parse::<usize>() {
            Ok(n) if (1..=q.options.len()).contains(&n) => {
                let ok = n - 1 == q.answer;
                if ok {
                    println!("✓ Correct.");
                } else {
                    println!(
                        "✗ Not quite. Answer: {}) {}",
                        q.answer + 1,
                        q.options[q.answer]
                    );
                }
                return Some(ok);
            }
            _ => println!("Type a number from 1 to {}.", q.options.len()),
        }
    }
}

/// Prints the explanation, used for the delayed "why" feedback.
pub fn explain(q: &Question) {
    if !q.explain.is_empty() {
        println!("Why: {}", q.explain);
    }
}
