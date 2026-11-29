// Try 3.6: run it (`course try`), read the error, guess the fix.

#[tokio::main]
async fn main() {
    let body = reqwest::get("http://127.0.0.1:9/cues.json")
        .await?
        .text()
        .await?;
    println!("{body}");
}
