use variant::route;

#[test]
fn routes() {
    assert_eq!(route(r#"{"type":"ping"}"#).as_deref(), Ok("pong"));
    assert_eq!(route(r#"{"text":"hi","type":"echo"}"#).as_deref(), Ok("hi"));
    assert_eq!(route(r#"{"type":"add","a":2,"b":-5}"#).as_deref(), Ok("-3"));
    assert!(route(r#"{"type":"Ping"}"#).is_err());
    assert!(route(r#"{"type":"add","a":1}"#).is_err());
    assert!(route("[]").is_err());
}
