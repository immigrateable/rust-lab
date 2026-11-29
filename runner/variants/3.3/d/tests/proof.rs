use std::io::ErrorKind;
use variant::{Config, load_config};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn defaults_when_missing() {
    let d = temp_dir("cfg-missing");
    assert_eq!(
        load_config(&d.join("none.conf")).unwrap(),
        Config::default()
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn reads_values() {
    let d = temp_dir("cfg-read");
    let p = d.join("app.conf");
    std::fs::write(&p, "# settings\nlang = de\n\ncolor = red\n font_size=20 \n").unwrap();
    assert_eq!(
        load_config(&p).unwrap(),
        Config {
            lang: "de".into(),
            font_size: 20
        }
    );
    std::fs::write(&p, "lang = fr\n").unwrap();
    assert_eq!(
        load_config(&p).unwrap(),
        Config {
            lang: "fr".into(),
            font_size: 16
        }
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn errors() {
    let d = temp_dir("cfg-err");
    assert!(load_config(&d).is_err());
    let p = d.join("bad.conf");
    std::fs::write(&p, "font_size = big\n").unwrap();
    assert_eq!(load_config(&p).unwrap_err().kind(), ErrorKind::InvalidData);
    std::fs::remove_dir_all(d).unwrap();
}
