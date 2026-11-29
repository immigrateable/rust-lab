use tpack_mixed::{CheckError, Decision, check};

const M: &str = r#"{
  "version": "1.3.0",
  "notes": "VTT styles",
  "platforms": {
    "darwin-aarch64": {"signature": "sig", "url": "https://dl/x.tar.gz"},
    "windows-x86_64": {"signature": "", "url": "https://dl/y.zip"},
    "linux-x86_64": {"signature": "sig", "url": "http://dl/z.tar.gz"}
  }
}"#;

#[test]
fn decisions() {
    assert_eq!(
        check(M, "1.2.9", "darwin-aarch64"),
        Ok(Decision::Update {
            version: "1.3.0".into(),
            url: "https://dl/x.tar.gz".into(),
            notes: "VTT styles".into()
        })
    );
    assert_eq!(check(M, "1.3.0", "darwin-aarch64"), Ok(Decision::UpToDate));
    assert_eq!(check(M, "1.10.0", "darwin-aarch64"), Ok(Decision::UpToDate));
    assert_eq!(
        check(M, "1.0.0", "windows-x86_64"),
        Ok(Decision::NotForThisPlatform)
    );
    assert_eq!(
        check(M, "1.0.0", "linux-x86_64"),
        Ok(Decision::NotForThisPlatform)
    );
    assert_eq!(
        check(M, "1.0.0", "darwin-x86_64"),
        Ok(Decision::NotForThisPlatform)
    );
}

#[test]
fn errors() {
    assert!(matches!(
        check("{", "1.0.0", "x"),
        Err(CheckError::BadManifest(_))
    ));
    assert!(matches!(
        check(r#"{"version":"1.0.0"}"#, "1.0.0", "x"),
        Err(CheckError::BadManifest(_))
    ));
    assert_eq!(
        check(M, "1.0", "x"),
        Err(CheckError::BadVersion("1.0".into()))
    );
    assert_eq!(
        check(&M.replace("1.3.0", "1.3.x"), "1.0.0", "x"),
        Err(CheckError::BadVersion("1.3.x".into()))
    );
}
