// Try 1.1: run it (`course try`), read the error, guess the fix.

fn print_title(t: String) {
    println!("Now dubbing: {t}");
}

fn main() {
    let title = String::from("Dub night");
    print_title(title);
    println!("Saved: {title}");
}
