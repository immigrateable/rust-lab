use variant::spawn_counter;

#[tokio::test]
async fn counts_until_closed() {
    let (tx, handle) = spawn_counter();
    let tx2 = tx.clone();
    tx.send("one two".into()).await.unwrap();
    tokio::spawn(async move {
        for _ in 0..100 {
            tx2.send("a b c".into()).await.unwrap();
        }
    })
    .await
    .unwrap();
    tx.send(String::new()).await.unwrap();
    drop(tx);
    assert_eq!(handle.await.unwrap(), 302);
}

#[tokio::test]
async fn nothing_sent() {
    let (tx, handle) = spawn_counter();
    drop(tx);
    assert_eq!(handle.await.unwrap(), 0);
}
