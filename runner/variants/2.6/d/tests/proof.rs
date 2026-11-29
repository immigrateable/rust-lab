use variant::channel;

#[test]
fn clones_feed_one_inbox() {
    let (tx, inbox) = channel();
    let tx2 = tx.clone();
    tx.send("a");
    tx2.send("b");
    tx.send("c");
    assert_eq!(inbox.take(), ["a", "b", "c"]);
    assert!(inbox.take().is_empty());
    tx2.send("d");
    assert_eq!(inbox.take(), ["d"]);
}

#[test]
fn channels_are_separate() {
    let (a, ia) = channel();
    let (b, ib) = channel();
    a.send("for a");
    b.send("for b");
    assert_eq!(ia.take(), ["for a"]);
    assert_eq!(ib.take(), ["for b"]);
}

#[test]
fn sender_outlives_scope() {
    let (tx, inbox) = channel();
    {
        let t = tx.clone();
        t.send("x");
    }
    drop(tx);
    assert_eq!(inbox.take(), ["x"]);
}
