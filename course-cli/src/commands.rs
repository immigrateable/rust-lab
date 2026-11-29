//! Every `course` command. Stateless: the web page keeps progress; this builds and grades work
//! and prints pass codes.

use crate::catalog::{Catalog, Exercise, Variant, package_name};
use crate::check::{self, Spec, Verdict};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SECOND_EXAMPLE: &str = "<!-- second-example -->";

pub fn run(args: &[String], root: &Path, cat: &Catalog) -> Result<(), String> {
    let cmd = args.first().map_or("help", String::as_str);
    let arg = args
        .get(1)
        .map(String::as_str)
        .filter(|a| !a.starts_with("--"));
    let flag = |f: &str| args.iter().any(|a| a == f);
    match cmd {
        "try" => try_step(root, cat, arg.ok_or("Usage: course try <skill>   e.g. course try 1.2")?),
        "check" if flag("--all") => {
            check_all(root, cat);
            Ok(())
        }
        "check" => check(
            root,
            cat,
            arg.ok_or("Usage: course check <id> [--watch]   e.g. course check 1.2-ex3")?,
            flag("--watch"),
        ),
        "prove" => match (arg, args.get(2)) {
            (Some(skill), Some(variant)) => prove_named(root, cat, skill, variant),
            _ => Err("Usage: course prove <skill> <variant>   e.g. course prove 1.2 b (the page names the variant)".into()),
        },
        "export" => export(root, cat),
        "doctor" => doctor(root),
        "verify" => verify(root, cat),
        "help" | "--help" | "-h" => {
            help();
            Ok(())
        }
        other => Err(format!("Unknown command `{other}`. Try `course help`.")),
    }
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

fn try_step(root: &Path, cat: &Catalog, id: &str) -> Result<(), String> {
    let l = cat
        .lesson(id)
        .ok_or_else(|| format!("No skill `{id}`. Skill ids look like 1.2."))?;
    let pkg = l
        .try_pkg
        .as_deref()
        .ok_or_else(|| format!("{id} is a project: it has no Try."))?;
    println!(
        "Try {id} {}\nRead the error and guess the fix; the page tells you if you were right.",
        l.meta.title
    );
    println!("File: {}\n", rel(root, &l.try_dir.join("src/main.rs")));
    let (_, out) = check::cargo(root, &["run", "-q", "-p", pkg]);
    println!("{}", check::first_failure(&out));
    Ok(())
}

fn prove_dir(root: &Path, skill: &str, variant: &str) -> PathBuf {
    root.join("work")
        .join(format!("prove-{}-{variant}", skill.replace('.', "-")))
}

fn files_in(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

fn make_crate(dir: &Path, name: &str, v: &Variant) -> Result<(), String> {
    let lib = v.dir.join("stub.rs");
    let lib = lib.as_path();
    // absolute: cargo-mutants copies the crate elsewhere, which breaks relative paths
    let testkit = dir
        .parent()
        .and_then(Path::parent)
        .map(|root| {
            root.join("testkit")
                .display()
                .to_string()
                .replace('\\', "/")
        })
        .unwrap_or_default();
    let err = |e: std::io::Error| format!("{}: {e}", dir.display());
    fs::create_dir_all(dir.join("src")).map_err(err)?;
    // lib first: a Cargo.toml without its lib would break every cargo command in the workspace
    check::copy_fresh(lib, &dir.join("src/lib.rs")).map_err(err)?;
    let features = &v.meta.testkit_features;
    let toml = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n# Standalone: not a member of the course workspace.\n[workspace]\n\n# Fixed lib name so hidden tests can `use variant::...`.\n[lib]\nname = \"variant\"\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\", features = {features:?} }}\n"
    );
    let mut toml = toml;
    if !v.meta.dependencies.is_empty() {
        toml.push_str("\n[dependencies]\n");
        for (krate, version) in &v.meta.dependencies {
            // A value like `{ version = "1", features = ["derive"] }` is written as is.
            let spec = if version.starts_with('{') {
                version.clone()
            } else {
                format!("\"{version}\"")
            };
            toml.push_str(&format!("{krate} = {spec}\n"));
        }
    }
    if !v.meta.features.is_empty() {
        toml.push_str("\n[features]\n");
        for (name, enables) in &v.meta.features {
            let list: Vec<String> = enables.iter().map(|e| format!("{e:?}")).collect();
            toml.push_str(&format!("{name} = [{}]\n", list.join(", ")));
        }
    }
    fs::write(dir.join("Cargo.toml"), toml).map_err(err)?;
    Ok(())
}

/// Deletes a generated crate directory when dropped, even on early return.
struct RemoveDir(PathBuf);

impl Drop for RemoveDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Checks a variant crate in `work_dir` against the hidden tests in the runner.
fn check_variant(root: &Path, work_dir: &Path, v: &Variant) -> Result<Verdict, String> {
    let pkg = package_name(work_dir)?;
    let _guards =
        check::temp_tests(work_dir, &files_in(&v.dir.join("tests"))).map_err(|e| e.to_string())?;
    let mnc = files_in(&v.dir.join("fail"));
    Ok(check::run(
        root,
        &Spec {
            package: &pkg,
            standalone: true,
            dir: work_dir,
            banned: &v.meta.banned,
            must_not_compile: &mnc,
            required: &v.meta.required,
            test_features: &v.meta.test_features,
            mutants_min: v.meta.mutants_min,
            targets: &v.meta.targets,
        },
    ))
}

fn exercise_spec(ex: &Exercise) -> (Vec<PathBuf>, &Exercise) {
    (
        ex.meta
            .must_not_compile
            .iter()
            .map(|p| ex.dir.join(p))
            .collect(),
        ex,
    )
}

fn check_exercise(root: &Path, ex: &Exercise) -> Verdict {
    let (mnc, ex) = exercise_spec(ex);
    check::run(
        root,
        &Spec {
            package: &ex.package,
            standalone: false,
            dir: &ex.dir,
            banned: &ex.meta.banned,
            must_not_compile: &mnc,
            required: &ex.meta.required,
            test_features: &ex.meta.test_features,
            mutants_min: ex.meta.mutants_min,
            targets: &ex.meta.targets,
        },
    )
}

fn check(root: &Path, cat: &Catalog, id: &str, watch: bool) -> Result<(), String> {
    if let Some(rest) = id.strip_prefix("prove-") {
        return check_prove_id(root, cat, rest, watch);
    }
    let (_, ex) = cat
        .exercise(id)
        .ok_or_else(|| format!("No exercise `{id}`. Ids look like 1.1-ex2."))?;
    loop {
        println!(
            "Checking {id} … ({})",
            rel(root, &ex.dir.join("src/lib.rs"))
        );
        match check_exercise(root, ex) {
            Verdict::Pass => {
                println!("✓ Passes\nPASS {id}  code: {}", pass_code(id));
                return Ok(());
            }
            Verdict::Fail { stage, first } => println!(
                "✗ {stage}\n{first}\n(full output: cargo test -p {} · hints are on the page)",
                ex.package
            ),
        }
        if !watch {
            return Ok(());
        }
        wait_for_change(&ex.dir);
    }
}

fn wait_for_change(dir: &Path) {
    let before = check::src_snapshot(dir);
    println!("Watching for saves… (Ctrl-C to stop)");
    while check::src_snapshot(dir) == before {
        std::thread::sleep(Duration::from_millis(500));
    }
    println!();
}

// ---------- Web page: pass codes and export ----------

/// Pass code the page accepts for `id`: 4 letters from FNV-1a over a salt and the id.
/// Not secret: the page holds every code, as git.multiaki.com's gitpass does.
pub fn pass_code(id: &str) -> String {
    const ALPHA: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in format!("rustdub-v1|{id}").bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    let letters: String = (0..4)
        .map(|i| char::from(ALPHA[usize::try_from((h >> (i * 16)) % 24).unwrap_or(0)]))
        .collect();
    format!("{id}-{letters}")
}

fn find_variant<'a>(cat: &'a Catalog, skill: &str, name: &str) -> Result<&'a Variant, String> {
    cat.lesson(skill)
        .ok_or_else(|| format!("No skill `{skill}`."))?
        .variants
        .iter()
        .find(|v| v.name == name)
        .ok_or_else(|| format!("Skill {skill} has no variant `{name}`."))
}

/// Page mode: the page picks the unseen variant; this only builds its crate.
fn prove_named(root: &Path, cat: &Catalog, skill: &str, name: &str) -> Result<(), String> {
    let v = find_variant(cat, skill, name)?;
    let dir = prove_dir(root, skill, name);
    if !dir.exists() {
        let crate_name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        make_crate(&dir, &crate_name, v)?;
    }
    println!(
        "Prove {skill} ({name}). No hints; tests are hidden.\n\n{}\n\nOpen: {}\nThen: cargo course check prove-{skill}-{name} --watch",
        v.meta.task,
        rel(root, &dir.join("src/lib.rs"))
    );
    Ok(())
}

/// Page mode: grades `prove-<skill>-<variant>` and prints its pass code. Records nothing locally.
fn check_prove_id(root: &Path, cat: &Catalog, rest: &str, watch: bool) -> Result<(), String> {
    let (skill, name) = rest
        .rsplit_once('-')
        .ok_or("Prove ids look like prove-1.1-a.")?;
    let v = find_variant(cat, skill, name)?;
    let dir = prove_dir(root, skill, name);
    if !dir.exists() {
        return Err(format!("Build it first: cargo course prove {skill} {name}"));
    }
    loop {
        println!(
            "Checking prove-{skill}-{name} … ({})",
            rel(root, &dir.join("src/lib.rs"))
        );
        match check_variant(root, &dir, v)? {
            Verdict::Pass => {
                let id = format!("prove-{skill}-{name}");
                println!("✓ Passes\nPASS {id}  code: {}", pass_code(&id));
                return Ok(());
            }
            Verdict::Fail { stage, first } => println!("✗ {stage}\n{first}"),
        }
        if !watch {
            return Ok(());
        }
        wait_for_change(&dir);
    }
}

/// Everything the page build needs, as JSON on stdout (site/build.js reads it).
fn export(root: &Path, cat: &Catalog) -> Result<(), String> {
    let lessons: Vec<serde_json::Value> = cat
        .lessons
        .iter()
        .map(|l| {
            let learn = fs::read_to_string(l.dir.join("learn.md")).unwrap_or_default();
            let (first, second) = learn
                .split_once(SECOND_EXAMPLE)
                .map_or((learn.as_str(), ""), |(a, b)| (a, b));
            serde_json::json!({
                "meta": l.meta,
                "learn": first.trim(),
                "second_example": second.trim(),
                "try_dir": rel(root, &l.try_dir),
                "exercises": l.exercises.iter().map(|e| serde_json::json!({
                    "meta": e.meta,
                    "file": rel(root, &e.dir.join("src/lib.rs")),
                    "code": pass_code(&e.meta.id),
                    "solution": solution_files(root, e).iter().map(|(dest, src)| serde_json::json!({
                        "path": dest.display().to_string(),
                        "text": fs::read_to_string(src).unwrap_or_default(),
                    })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
                "variants": l.variants.iter().map(|v| serde_json::json!({
                    "name": v.name,
                    "task": v.meta.task,
                    "code": pass_code(&format!("prove-{}-{}", l.meta.id, v.name)),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let out = serde_json::json!({
        "phases": cat.phases,
        "setup_code": pass_code("setup"),
        "lessons": lessons,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn doctor(root: &Path) -> Result<(), String> {
    let mut ok = true;
    for (name, args) in [
        ("cargo", vec!["--version"]),
        ("clippy", vec!["clippy", "--version"]),
        ("rustfmt", vec!["fmt", "--version"]),
    ] {
        let (good, out) = check::cargo(root, &args);
        ok &= good;
        println!(
            "{} {name}: {}",
            if good { "✓" } else { "✗" },
            out.lines().next().unwrap_or("").trim()
        );
    }
    later_tools();
    if ok {
        println!("PASS setup  code: {}", pass_code("setup"));
        Ok(())
    } else {
        Err("Fix the ✗ items: rustup component add clippy rustfmt".into())
    }
}

/// Tools only phase 4 needs. Shown for information; they don't affect the setup pass.
fn later_tools() {
    let run = |cmd: &str, args: &[&str]| {
        std::process::Command::new(cmd)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let wasm = run("rustup", &["target", "list", "--installed"])
        .is_some_and(|t| t.contains("wasm32-unknown-unknown"));
    let tools = [
        (
            "wasm32 target",
            wasm,
            "rustup target add wasm32-unknown-unknown",
        ),
        (
            "wasm-bindgen-test-runner",
            run("wasm-bindgen-test-runner", &["--version"]).is_some(),
            "cargo install wasm-bindgen-cli --version 0.2.130 --locked",
        ),
        (
            "node",
            run("node", &["--version"]).is_some(),
            "install Node.js 20 or later",
        ),
    ];
    println!("\nFor phase 4 (Rust in the browser), not needed before:");
    for (name, good, fix) in tools {
        if good {
            println!("  ✓ {name}");
        } else {
            println!("  ✗ {name}: {fix}");
        }
    }
}

fn check_all(root: &Path, cat: &Catalog) {
    let (mut pass, mut total) = (0, 0);
    for l in &cat.lessons {
        for ex in &l.exercises {
            total += 1;
            match check_exercise(root, ex) {
                Verdict::Pass => {
                    pass += 1;
                    println!("✓ {}", ex.meta.id);
                }
                Verdict::Fail { stage, .. } => println!("✗ {} ({stage})", ex.meta.id),
            }
        }
    }
    println!("\n{pass}/{total} exercises pass.");
}

/// Author check: every stub fails, every solution passes, every Try program fails.
fn verify(root: &Path, cat: &Catalog) -> Result<(), String> {
    let mut bad: Vec<String> = Vec::new();
    for stale in fs::read_dir(root.join("work"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if stale.file_name().to_string_lossy().starts_with("verify-") {
            let _ = fs::remove_dir_all(stale.path());
        }
    }
    for l in &cat.lessons {
        let id = &l.meta.id;
        // A project is only its milestones: no cards, variants or Try.
        if let Some(try_pkg) = &l.try_pkg {
            if l.meta.cards.len() != 5 {
                bad.push(format!(
                    "{id}: needs 5 flashcards, has {}",
                    l.meta.cards.len()
                ));
            }
            if l.variants.len() < 3 {
                bad.push(format!("{id}: needs 3 variants, has {}", l.variants.len()));
            }
            let (ok, _) = check::cargo(root, &["run", "-q", "-p", try_pkg]);
            println!("{} {id} try fails as intended", if ok { "✗" } else { "✓" });
            if ok {
                bad.push(format!("{id} try: runs cleanly but should fail"));
            }
        }
        for ex in &l.exercises {
            let stub_fails = matches!(check_exercise(root, ex), Verdict::Fail { .. });
            let files = solution_files(root, ex);
            if files.is_empty() {
                bad.push(format!("{}: no solution in runner/solutions", ex.meta.id));
                continue;
            }
            // Swap in the required exercises' solutions and this one's; put every original back
            // afterwards, even when a swap fails half way.
            let mut originals = Vec::new();
            let swapped = ex
                .meta
                .requires
                .iter()
                .try_for_each(|dep| {
                    let (_, d) = cat
                        .exercise(dep)
                        .ok_or_else(|| format!("{}: requires unknown {dep}", ex.meta.id))?;
                    swap_in(&d.dir, &solution_files(root, d), &mut originals)
                })
                .and_then(|()| swap_in(&ex.dir, &files, &mut originals));
            let sol_verdict = swapped.is_ok().then(|| check_exercise(root, ex));
            for (path, original) in originals.into_iter().rev() {
                match original {
                    Some(bytes) => fs::write(&path, bytes).map_err(|e| e.to_string())?,
                    None => fs::remove_file(&path).map_err(|e| e.to_string())?,
                }
            }
            swapped?;
            report(
                &mut bad,
                &ex.meta.id,
                stub_fails,
                sol_verdict.expect("swapped"),
            );
        }
        for v in &l.variants {
            let name = format!("verify-{}-{}", id.replace('.', "-"), v.name);
            let dir = root.join("work").join(&name);
            make_crate(&dir, &name, v)?;
            let _cleanup = RemoveDir(dir.clone());
            let stub_fails = matches!(check_variant(root, &dir, v)?, Verdict::Fail { .. });
            check::copy_fresh(&v.dir.join("solution.rs"), &dir.join("src/lib.rs"))
                .map_err(|e| e.to_string())?;
            let sol_verdict = check_variant(root, &dir, v)?;
            report(
                &mut bad,
                &format!("{id} variant {}", v.name),
                stub_fails,
                sol_verdict,
            );
        }
    }
    if bad.is_empty() {
        println!("\nAll content verified.");
        Ok(())
    } else {
        Err(format!(
            "\n{} problem(s):\n  {}",
            bad.len(),
            bad.join("\n  ")
        ))
    }
}

/// A file and its content before `swap_in` (None: it didn't exist).
type Original = (PathBuf, Option<Vec<u8>>);

/// Copies solution files into `dir`, recording in `originals` what to put back (each path
/// once, so a file swapped twice still gets its first content back).
fn swap_in(
    dir: &Path,
    files: &[(PathBuf, PathBuf)],
    originals: &mut Vec<Original>,
) -> Result<(), String> {
    for (dest, src) in files {
        let to = dir.join(dest);
        if !originals.iter().any(|(p, _)| *p == to) {
            originals.push((to.clone(), fs::read(&to).ok()));
        }
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        check::copy_fresh(src, &to).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Solution files as (path inside the crate, source). Either `runner/solutions/<pkg>.rs`
/// (replaces src/lib.rs) or a `runner/solutions/<pkg>/` folder that mirrors the crate.
fn solution_files(root: &Path, ex: &Exercise) -> Vec<(PathBuf, PathBuf)> {
    let base = root.join("runner/solutions");
    let single = base.join(format!("{}.rs", ex.package));
    if single.is_file() {
        return vec![(PathBuf::from("src/lib.rs"), single)];
    }
    let dir = base.join(&ex.package);
    let mut out = Vec::new();
    let mut stack = vec![dir.clone()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel_path) = p.strip_prefix(&dir) {
                out.push((rel_path.to_path_buf(), p.clone()));
            }
        }
    }
    out.sort();
    out
}

fn report(bad: &mut Vec<String>, what: &str, stub_fails: bool, sol: Verdict) {
    let sol_ok = matches!(sol, Verdict::Pass);
    println!("{} {what}", if stub_fails && sol_ok { "✓" } else { "✗" });
    if !stub_fails {
        bad.push(format!("{what}: starting code already passes"));
    }
    if let Verdict::Fail { stage, first } = sol {
        bad.push(format!("{what}: solution fails {stage}: {first}"));
    }
}

fn help() {
    println!(
        "Lessons, hints and your progress are on https://rust.multiaki.com. This tool builds and grades your code.

course doctor                 check the toolchain (prints the setup pass code)
course try <skill>            run the skill's broken program (e.g. course try 1.2)
course check <id> [--watch]   grade an exercise (1.2-ex3) or a Prove task (prove-1.2-b);
                              prints a pass code when it passes; --watch reruns on save
course prove <skill> <v>      build the Prove or gate task the page names (e.g. course prove 1.2 b)
course check --all            grade every exercise
course verify                 author check of all content
course export                 JSON for the web page build (site/build.js)"
    );
}

#[cfg(test)]
mod tests {
    use super::pass_code;

    #[test]
    fn pass_codes_are_stable() {
        // site/build.js and the page only copy these strings, so this pins the format.
        assert_eq!(pass_code("setup"), pass_code("setup"));
        assert_ne!(pass_code("1.1-ex1"), pass_code("1.1-ex2"));
        let c = pass_code("1.1-ex1");
        assert!(c.starts_with("1.1-ex1-") && c.len() == "1.1-ex1-".len() + 4);
    }
}
