// Try 3.2: run it (`course try`), read the error, guess the fix.

/// Shift a subtitle file.
#[derive(clap::Parser)]
struct Args {
    /// Milliseconds to shift by.
    #[arg(long)]
    by: i64,
}

fn main() {
    let args = Args::parse();
    println!("shifting by {} ms", args.by);
}
