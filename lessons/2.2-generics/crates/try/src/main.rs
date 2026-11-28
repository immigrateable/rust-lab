// Try 2.2: run it (`course try`), read the error, guess the fix.

fn largest<T>(xs: &[T]) -> &T {
    let mut best = &xs[0];
    for x in xs {
        if x > best {
            best = x;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&["hola", "adiós"]));
}
