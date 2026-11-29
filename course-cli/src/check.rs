//! The three checks (Works, Clean, must-not-compile) run through cargo.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::catalog::Targets;

pub enum Verdict {
    Pass,
    Fail { stage: &'static str, first: String },
}

/// What to check: one crate plus its extra rules.
pub struct Spec<'a> {
    pub package: &'a str,
    /// Standalone crate (prove/verify): built via its own manifest, sharing the root target dir.
    pub standalone: bool,
    pub dir: &'a Path,
    pub banned: &'a [String],
    pub must_not_compile: &'a [PathBuf],
    pub required: &'a [String],
    pub test_features: &'a [String],
    pub mutants_min: Option<u32>,
    /// Extra targets: build for them, and run the tests on wasm32 when asked (the runner is set
    /// in .cargo/config.toml).
    pub targets: &'a Targets,
}

/// Runs cargo in the course root. Returns success and stderr+stdout.
pub fn cargo(root: &Path, args: &[&str]) -> (bool, String) {
    cargo_in(root, args, true)
}

/// `shared_target`: build into the root target dir. cargo-mutants must not: its
/// mutated builds would overwrite the real ones there.
fn cargo_in(root: &Path, args: &[&str], shared_target: bool) -> (bool, String) {
    // `cargo course ...` sets $CARGO; otherwise rely on PATH.
    let cargo_bin = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo_bin);
    cmd.args(args)
        .current_dir(root)
        .env("CARGO_TERM_COLOR", "never")
        .env_remove("CARGO_TARGET_DIR");
    if shared_target {
        cmd.env("CARGO_TARGET_DIR", root.join("target"));
    }
    match cmd.output() {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stderr).into_owned();
            s.push_str(&String::from_utf8_lossy(&o.stdout));
            (o.status.success(), s)
        }
        Err(e) => (
            false,
            format!(
                "error: could not run cargo ({e}). Is the Rust toolchain on your PATH? See README, Setup."
            ),
        ),
    }
}

/// `-p <pkg>` for workspace crates, `--manifest-path <dir>/Cargo.toml` for standalone ones.
fn cargo_for(root: &Path, spec: &Spec, cmd: &str, extra: &[&str]) -> (bool, String) {
    let manifest = spec.dir.join("Cargo.toml").display().to_string();
    let mut args: Vec<&str> = vec![cmd];
    if spec.standalone {
        args.extend(["--manifest-path", manifest.as_str()]);
    } else {
        args.extend(["-p", spec.package]);
    }
    args.extend_from_slice(extra);
    cargo(root, &args)
}

pub fn run(root: &Path, spec: &Spec) -> Verdict {
    // Ctrl-C during watch mode skips destructors, so clear leftover must-not-compile files.
    for e in fs::read_dir(spec.dir.join("tests"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if e.file_name().to_string_lossy().starts_with("course_mnc_") {
            let _ = fs::remove_file(e.path());
        }
    }
    let pkg = spec.package;
    let (ok, out) = cargo_for(root, spec, "test", &["--quiet"]);
    if !ok {
        return fail("Works", first_failure(&out));
    }
    for f in spec.test_features {
        let (ok, out) = cargo_for(root, spec, "test", &["--quiet", "--features", f]);
        if !ok {
            return fail(
                "Works",
                format!("with --features {f}: {}", first_failure(&out)),
            );
        }
    }
    const WASM: &str = "wasm32-unknown-unknown";
    if spec.targets.wasm_tests {
        let (ok, out) = cargo_for(root, spec, "test", &["--target", WASM]);
        if !ok {
            return fail("Works", format!("on wasm32: {}", first_failure(&out)));
        }
    }
    // A target already covered by the wasm test run needs no separate build.
    for t in spec
        .targets
        .targets
        .iter()
        .filter(|t| !(spec.targets.wasm_tests && *t == WASM))
    {
        let (ok, out) = cargo_for(root, spec, "build", &["--quiet", "--lib", "--target", t]);
        if !ok {
            return fail(
                "Works",
                format!("building for {t}: {}", first_failure(&out)),
            );
        }
    }
    let (ok, out) = cargo_for(
        root,
        spec,
        "clippy",
        &["--all-targets", "--quiet", "--", "-D", "warnings"],
    );
    if !ok {
        return fail("Clean (clippy)", first_failure(&out));
    }
    let (ok, _) = cargo_for(root, spec, "fmt", &["--", "--check"]);
    if !ok {
        return fail(
            "Clean (format)",
            if spec.standalone {
                format!(
                    "Formatting differs. Run: cargo fmt --manifest-path {}/Cargo.toml",
                    spec.dir.display()
                )
            } else {
                format!("Formatting differs. Run: cargo fmt -p {pkg}")
            },
        );
    }
    if let Some(hit) = banned_hit(spec.dir, spec.banned) {
        return fail("Clean (banned pattern)", hit);
    }
    if let Some(missing) = required_missing(spec.dir, spec.required) {
        return fail(
            "Clean (required)",
            format!("`{missing}` must appear in src/ for this exercise"),
        );
    }
    for (i, file) in spec.must_not_compile.iter().enumerate() {
        if let Some(v) = must_not_compile(root, spec, file, i) {
            return v;
        }
    }
    if let Some(min) = spec.mutants_min
        && let Some(v) = mutants(root, spec, min)
    {
        return v;
    }
    Verdict::Pass
}

/// The Tested check: run cargo-mutants and require `min`% of injected bugs to be caught.
fn mutants(root: &Path, spec: &Spec, min: u32) -> Option<Verdict> {
    let out_dir = root.join("target/mutants").join(spec.package);
    let _ = fs::create_dir_all(&out_dir);
    let out_s = out_dir.display().to_string();
    let dir_s = spec.dir.display().to_string();
    let mut args = vec!["mutants", "--no-shuffle", "--output", out_s.as_str()];
    if spec.standalone {
        args.extend(["--dir", dir_s.as_str()]);
    } else {
        args.extend(["--package", spec.package]);
    }
    let (_, out) = cargo_in(root, &args, false);
    let Some((caught, missed)) = mutant_counts(&out) else {
        return Some(fail(
            "Tested",
            format!(
                "cargo-mutants gave no result. Installed? `cargo install cargo-mutants`\n{}",
                first_failure(&out)
            ),
        ));
    };
    let total = caught + missed;
    if total == 0 || caught * 100 >= min * total {
        return None;
    }
    let missed_file = out_dir.join("mutants.out/missed.txt");
    let shown = missed_file
        .strip_prefix(root)
        .unwrap_or(&missed_file)
        .display();
    Some(fail(
        "Tested",
        format!(
            "Your tests caught {caught} of {total} injected bugs ({}%); {min}% needed.\n  Bugs your tests missed: {shown}\n  Some survivors change nothing a test can see (like `<` vs `<=` where both give the same result); skip those.",
            caught * 100 / total
        ),
    ))
}

/// Parses cargo-mutants' summary, e.g. "8 mutants tested in 4s: 1 missed, 6 caught, 1 unviable".
fn mutant_counts(out: &str) -> Option<(u32, u32)> {
    let line = out.lines().find(|l| l.contains("mutants tested"))?;
    let tail = line.split_once(": ")?.1;
    let count = |word: &str| {
        tail.split(',')
            .filter_map(|part| {
                let mut it = part.split_whitespace();
                let n = it.next()?.parse::<u32>().ok()?;
                (it.next()? == word).then_some(n)
            })
            .sum::<u32>()
    };
    Some((count("caught"), count("missed") + count("timeouts")))
}

fn required_missing<'a>(dir: &Path, required: &'a [String]) -> Option<&'a str> {
    if required.is_empty() {
        return None;
    }
    let mut files = Vec::new();
    rs_files(&dir.join("src"), &mut files);
    let text: String = files
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .collect();
    required
        .iter()
        .find(|r| !text.contains(r.as_str()))
        .map(String::as_str)
}

fn fail(stage: &'static str, first: String) -> Verdict {
    Verdict::Fail { stage, first }
}

/// The first useful line of cargo output: a compiler error with its location,
/// or a test panic with its message.
pub fn first_failure(out: &str) -> String {
    let lines: Vec<&str> = out.lines().collect();
    let is_error = |l: &&str| {
        l.starts_with("error[")
            || (l.starts_with("error:")
                && !l.starts_with("error: could not compile")
                && !l.starts_with("error: test failed")
                && !l.starts_with("error: aborting"))
    };
    if let Some(i) = lines.iter().position(is_error) {
        let mut s = lines[i].to_string();
        if let Some(loc) = lines[i + 1..]
            .iter()
            .take(3)
            .find(|l| l.trim_start().starts_with("-->"))
        {
            s.push_str("\n  ");
            s.push_str(loc.trim());
        }
        return s;
    }
    if let Some(i) = lines.iter().position(|l| l.contains("panicked at")) {
        let test = lines[..i]
            .iter()
            .rev()
            .find_map(|l| l.strip_prefix("---- "))
            .and_then(|l| l.split_whitespace().next());
        let place = lines[i]
            .split("panicked at ")
            .nth(1)
            .unwrap_or("")
            .trim_end_matches(':');
        let msg: Vec<&str> = lines[i + 1..]
            .iter()
            .take(3)
            .take_while(|l| !l.is_empty() && !l.starts_with("note:"))
            .copied()
            .collect();
        let head = test.map_or_else(
            || "A test failed".to_string(),
            |t| format!("Test `{t}` failed"),
        );
        return format!(
            "{head} at {place}
  {}",
            msg.join("\n  ")
        );
    }
    // wasm-bindgen-test-runner: "test name ... FAIL", then the thrown JS error's message.
    if let Some(i) = lines.iter().position(|l| l.ends_with("... FAIL")) {
        let test = lines[i]
            .trim_start_matches("test ")
            .trim_end_matches(" ... FAIL");
        let js = lines
            .iter()
            .position(|l| l.contains("JS exception that was thrown"));
        let msg = js.and_then(|j| lines.get(j + 1)).map_or("", |l| l.trim());
        return format!("Test `{test}` failed\n  {msg}");
    }
    lines
        .iter()
        .find(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with("Compiling") && !t.starts_with("warning")
        })
        .map_or_else(|| "unknown failure".to_string(), |l| (*l).to_string())
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Files under `src/` with their modification times, for watch mode.
pub fn src_snapshot(crate_dir: &Path) -> Vec<(PathBuf, Option<std::time::SystemTime>)> {
    let mut files = Vec::new();
    rs_files(&crate_dir.join("src"), &mut files);
    files.sort();
    files
        .into_iter()
        .map(|f| {
            let t = fs::metadata(&f).and_then(|m| m.modified()).ok();
            (f, t)
        })
        .collect()
}

fn banned_hit(dir: &Path, banned: &[String]) -> Option<String> {
    if banned.is_empty() {
        return None;
    }
    let mut files = Vec::new();
    rs_files(&dir.join("src"), &mut files);
    for f in files {
        let text = fs::read_to_string(&f).unwrap_or_default();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if let Some(p) = banned.iter().find(|p| code.contains(p.as_str())) {
                let name = f
                    .file_name()
                    .map(|s| s.to_string_lossy())
                    .unwrap_or_default();
                return Some(format!(
                    "`{p}` is not allowed in this exercise (src/{name}:{})",
                    n + 1
                ));
            }
        }
    }
    None
}

/// Copies with a fresh modification time; a plain copy keeps the source's mtime on macOS,
/// which makes cargo reuse a stale build.
pub fn copy_fresh(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::write(to, fs::read(from)?)
}

pub struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Copies `files` into `dir/tests/`; they are removed again when the guard drops.
pub fn temp_tests(dir: &Path, files: &[PathBuf]) -> std::io::Result<Vec<RemoveOnDrop>> {
    let tests = dir.join("tests");
    fs::create_dir_all(&tests)?;
    let mut guards = Vec::new();
    for f in files {
        let dest = tests.join(f.file_name().unwrap_or_default());
        copy_fresh(f, &dest)?;
        guards.push(RemoveOnDrop(dest));
    }
    Ok(guards)
}

/// Error codes that mean "a name is missing", not "the rule worked".
const WRONG_REASON: [&str; 5] = ["E0412", "E0422", "E0425", "E0432", "E0433"];

fn must_not_compile(root: &Path, spec: &Spec, file: &Path, i: usize) -> Option<Verdict> {
    let name = format!("course_mnc_{i}");
    let dest = spec.dir.join("tests").join(format!("{name}.rs"));
    let _ = fs::create_dir_all(spec.dir.join("tests"));
    if let Err(e) = copy_fresh(file, &dest) {
        return Some(fail(
            "Course error",
            format!("copy {}: {e}", file.display()),
        ));
    }
    let _guard = RemoveOnDrop(dest);
    let label = fs::read_to_string(file)
        .ok()
        .and_then(|t| {
            t.lines()
                .next()
                .map(|l| l.trim_start_matches('/').trim().to_string())
        })
        .unwrap_or_default();
    let (ok, out) = cargo_for(
        root,
        spec,
        "test",
        &["--test", &name, "--no-run", "--quiet"],
    );
    if ok {
        return Some(fail(
            "Must not compile",
            format!("This compiled but should not: {label}"),
        ));
    }
    if WRONG_REASON.iter().any(|c| out.contains(c)) {
        return Some(fail(
            "Must not compile",
            format!(
                "Failed for the wrong reason (a name is missing): {label}. Keep the names the task asks for."
            ),
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::mutant_counts;

    #[test]
    fn parses_mutant_summary() {
        let out = "Found 9 mutants\n9 mutants tested in 4s: 2 missed, 6 caught, 1 unviable\n";
        assert_eq!(mutant_counts(out), Some((6, 2)));
        assert_eq!(
            mutant_counts("4 mutants tested in 1s: 4 caught"),
            Some((4, 0))
        );
        assert_eq!(mutant_counts("no summary"), None);
    }
}
