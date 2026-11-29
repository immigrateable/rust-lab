use std::path::{Path, PathBuf};
use std::process::Command;
use testkit::http::{Response, serve};

const SRT: &str =
    "1\n00:00:01,000 --> 00:00:02,500\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nBye\n";
const VTT: &str =
    "WEBVTT\n\n00:00:01.000 --> 00:00:02.500\nHello\n\n00:00:03.000 --> 00:00:04.000\nBye\n";

fn temp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-subtool-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs the built binary in `dir`: (exit code, stdout, stderr).
fn subtool(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_subtool"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run subtool");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn convert_to_stdout_and_file() {
    let d = temp_dir("convert");
    std::fs::write(d.join("a.srt"), SRT).unwrap();
    assert_eq!(
        subtool(&d, &["convert", "a.srt", "--to", "vtt"]),
        (0, VTT.to_string(), String::new())
    );
    let (code, out, _) = subtool(&d, &["convert", "a.srt", "--to", "VTT", "-o", "b.vtt"]);
    assert_eq!((code, out.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(d.join("b.vtt")).unwrap(), VTT);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn shift_keeps_format() {
    let d = temp_dir("shift");
    std::fs::write(d.join("a.vtt"), VTT).unwrap();
    let (code, out, _) = subtool(&d, &["shift", "a.vtt", "--by", "-1500"]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "WEBVTT\n\n00:00:00.000 --> 00:00:01.000\nHello\n\n00:00:01.500 --> 00:00:02.500\nBye\n"
    );
    let (code, _, _) = subtool(&d, &["shift", "a.vtt", "--by", "250", "-o", "a2.vtt"]);
    assert_eq!(code, 0);
    assert!(
        std::fs::read_to_string(d.join("a2.vtt"))
            .unwrap()
            .contains("00:00:01.250 --> 00:00:02.750")
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn info_lines() {
    let d = temp_dir("info");
    std::fs::write(d.join("a.srt"), SRT).unwrap();
    std::fs::write(d.join("b.vtt"), "WEBVTT\n").unwrap();
    assert_eq!(
        subtool(&d, &["info", "a.srt", "b.vtt"]).1,
        "a.srt: srt, 2 cues\nb.vtt: vtt, 0 cues\n"
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn errors_and_exit_codes() {
    let d = temp_dir("errors");
    std::fs::write(d.join("a.srt"), SRT).unwrap();
    std::fs::write(d.join("bad.srt"), "1\nnot a timing\nx\n").unwrap();
    let (code, _, err) = subtool(&d, &["convert", "missing.srt", "--to", "vtt"]);
    assert_eq!(code, 1);
    assert!(err.starts_with("error: missing.srt: "), "{err}");
    let (code, _, err) = subtool(&d, &["convert", "a.srt", "--to", "ass"]);
    assert_eq!((code, err.trim()), (1, "error: unknown format `ass`"));
    let (code, _, err) = subtool(&d, &["info", "a.srt", "bad.srt"]);
    assert_eq!(
        (code, err.trim()),
        (1, "error: bad.srt: line 2: bad timing")
    );
    assert_eq!(subtool(&d, &[]).0, 2);
    assert_eq!(subtool(&d, &["shift", "a.srt"]).0, 2);
    let (code, out, _) = subtool(&d, &["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("convert") && out.contains("batch"), "{out}");
    assert_eq!(subtool(&d, &["--version"]).0, 0);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn batch_in_parallel() {
    let d = temp_dir("batch");
    for i in 0..6 {
        std::fs::write(d.join(format!("ep{i}.srt")), SRT).unwrap();
    }
    std::fs::write(d.join("done.vtt"), VTT).unwrap();
    std::fs::write(d.join("notes.txt"), "skip").unwrap();
    let (code, out, _) = subtool(&d, &["batch", ".", "--to", "vtt"]);
    assert_eq!((code, out.as_str()), (0, "converted 6, failed 0\n"));
    assert_eq!(std::fs::read_to_string(d.join("ep3.vtt")).unwrap(), VTT);
    assert!(!d.join("notes.vtt").exists());

    std::fs::write(d.join("broken.srt"), "nope").unwrap();
    let (code, _, err) = subtool(&d, &["batch", ".", "--to", "vtt"]);
    assert_eq!(code, 1);
    assert!(err.contains("broken.srt") && err.contains("ERROR"), "{err}");
    assert!(
        err.trim_end().ends_with("error: converted 6, failed 1"),
        "{err}"
    );
    assert_eq!(subtool(&d, &["batch", ".", "--to", "ass"]).0, 1);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn fetch_over_http() {
    let base = serve(|req| match req.path.as_str() {
        "/film.srt" => Response::new(200, SRT),
        "/junk" => Response::new(200, "<html>nope</html>"),
        _ => Response::new(404, ""),
    });
    let d = temp_dir("fetch");
    let (code, out, _) = subtool(
        &d,
        &["fetch", &format!("{base}/film.srt"), "-o", "film.srt"],
    );
    assert_eq!((code, out.as_str()), (0, "saved 2 cues to film.srt\n"));
    assert_eq!(std::fs::read_to_string(d.join("film.srt")).unwrap(), SRT);
    let (code, _, err) = subtool(&d, &["fetch", &format!("{base}/missing"), "-o", "x.srt"]);
    assert_eq!((code, err.trim()), (1, "error: server answered 404"));
    let (code, _, _) = subtool(&d, &["fetch", &format!("{base}/junk"), "-o", "y.srt"]);
    assert_eq!(code, 1);
    assert!(!d.join("y.srt").exists());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn verbose_logs_to_stderr() {
    let d = temp_dir("verbose");
    std::fs::write(d.join("a.srt"), SRT).unwrap();
    let (code, out, err) = subtool(&d, &["-v", "shift", "a.srt", "--by", "0", "-o", "b.srt"]);
    assert_eq!((code, out.as_str()), (0, ""));
    assert!(err.contains("DEBUG") || err.contains("INFO"), "{err}");
    let (_, _, quiet) = subtool(&d, &["shift", "a.srt", "--by", "0", "-o", "b.srt"]);
    assert_eq!(quiet, "");
    std::fs::remove_dir_all(d).unwrap();
}
