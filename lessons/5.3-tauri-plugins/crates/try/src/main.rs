// Try 5.3: run it (`course try`), read the message, guess the fix.
// `name` comes from the frontend, which a bug or an injected script could control.

use std::path::Path;

fn library_file(name: &str) -> std::path::PathBuf {
    Path::new("/Users/ana/Library/RustDub").join(name)
}

fn main() {
    for name in ["film.srt", "../../.ssh/id_ed25519", "/etc/hosts"] {
        let p = library_file(name);
        println!("{name:>24} -> {}", p.display());
        let inside = p.starts_with("/Users/ana/Library/RustDub") && !name.contains("..");
        assert!(inside, "`{name}` leads outside the library");
    }
}
