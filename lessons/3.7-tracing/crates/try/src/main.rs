// Try 3.7: run it (`course try`), read the error, guess the fix.

fn setup() {
    tracing_subscriber::fmt().init();
}

fn main() {
    setup();
    tracing::info!("starting");
    setup();
    tracing::info!("converted");
}
