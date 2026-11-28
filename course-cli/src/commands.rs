//! Every `course` command. Navigation never blocks; checks only record truth.

use crate::catalog::{Catalog, Exercise, Lesson, Variant, package_name};
use crate::check::{self, Spec, Verdict};
use crate::date;
use crate::progress::{GateAttempt, GateTask, Progress, QKind, QueueItem, State};
use crate::quiz;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Review gaps in days after a skill is learned (proof rule 3).
const INTERVALS: [i64; 5] = [1, 3, 7, 21, 60];
/// Most review items in one Recall session (ADHD rule 6).
const RECALL_CAP: usize = 10;
const SECOND_EXAMPLE: &str = "<!-- second-example -->";

pub fn run(args: &[String], root: &Path, cat: &Catalog, prog: &mut Progress) -> Result<(), String> {
    let cmd = args.first().map_or("home", String::as_str);
    let arg = args
        .get(1)
        .map(String::as_str)
        .filter(|a| !a.starts_with("--"));
    let flag = |f: &str| args.iter().any(|a| a == f);
    let result = match cmd {
        "home" => {
            home(cat, prog);
            Ok(())
        }
        "resume" => resume(root, cat, prog),
        "map" => {
            map(cat, prog);
            Ok(())
        }
        "go" => go(
            root,
            cat,
            prog,
            arg.ok_or("Usage: course go <id>   e.g. course go 1.2  or  course go 1.2-ex3")?,
        ),
        "left" => {
            left(cat, prog);
            Ok(())
        }
        "try" => try_step(root, cat, prog, arg),
        "learn" => learn(cat, prog, arg),
        "check" if flag("--all") => {
            check_all(root, cat);
            Ok(())
        }
        "check" => check(root, cat, prog, arg, flag("--watch")),
        "export" => export(root, cat),
        "hint" => hint(root, cat, prog, flag("--solution")),
        "prove" => match (arg, args.get(2)) {
            (Some(skill), Some(variant)) => prove_named(root, cat, skill, variant),
            _ => prove(root, cat, prog, arg),
        },
        "gate" => gate(root, cat, prog, &args[1..]),
        "review" => {
            review(cat, prog);
            Ok(())
        }
        "cards" => cards(cat, prog, arg, flag("--read")),
        "park" => park(prog, &args[1..]),
        "stuck" => {
            stuck(root, cat, prog);
            Ok(())
        }
        "doctor" => doctor(root),
        "verify" => verify(root, cat),
        "help" | "--help" | "-h" => {
            help();
            Ok(())
        }
        other => Err(format!("Unknown command `{other}`. Try `course help`.")),
    };
    prog.last_seen_day = Some(date::today());
    result
}

// ---------- shared helpers ----------

fn skill_of(id: &str) -> &str {
    let id = id.trim_start_matches("prove:");
    id.split('-').next().unwrap_or(id)
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

fn is_done(prog: &Progress, skill: &str) -> bool {
    matches!(prog.state(skill), State::Learned | State::Mastered)
}

fn next_exercise<'a>(l: &'a Lesson, prog: &Progress) -> Option<&'a Exercise> {
    l.exercises
        .iter()
        .find(|e| !prog.exercise_done(&l.meta.id, &e.meta.id))
}

/// The lesson the learner is on: focus if unfinished, else the first unfinished one.
fn current_lesson<'a>(cat: &'a Catalog, prog: &Progress) -> Option<&'a Lesson> {
    prog.focus
        .as_deref()
        .and_then(|f| cat.lesson(skill_of(f)))
        .filter(|l| !is_done(prog, &l.meta.id))
        .or_else(|| {
            cat.lessons
                .iter()
                .find(|l| prog.state(&l.meta.id) == State::Fading)
        })
        .or_else(|| cat.lessons.iter().find(|l| !is_done(prog, &l.meta.id)))
}

fn lesson_arg<'a>(
    cat: &'a Catalog,
    prog: &Progress,
    arg: Option<&str>,
) -> Result<&'a Lesson, String> {
    match arg {
        Some(id) => cat
            .lesson(skill_of(id))
            .ok_or_else(|| format!("No skill `{id}`. See `course map`.")),
        None => prog
            .focus
            .as_deref()
            .and_then(|f| cat.lesson(skill_of(f)))
            .or_else(|| current_lesson(cat, prog))
            .ok_or_else(|| "No lesson to pick. See `course map`.".to_string()),
    }
}

struct Next {
    label: String,
    command: String,
}

fn step_for(l: &Lesson, prog: &Progress) -> Next {
    let id = &l.meta.id;
    let rec = prog.skills.get(id);
    let steps = rec.map(|r| &r.steps);
    let next = |label: String, command: String| Next { label, command };
    if rec.is_some_and(|r| r.state == State::Fading) {
        return next(
            format!("{id} is fading: prove it on a fresh variant (~15 min)"),
            format!("course prove {id}"),
        );
    }
    if rec.is_some_and(|r| r.active_variant.is_some()) {
        return next(
            format!("{id} Prove in progress (~15 min)"),
            "course check --watch".into(),
        );
    }
    if steps.is_none_or(|s| s.try_.is_none()) {
        return next(
            format!("{id} {}: Try (~10 min)", l.meta.title),
            format!("course try {id}"),
        );
    }
    if steps.is_none_or(|s| s.learn_check.is_none()) {
        return next(
            format!("{id} {}: Learn (~10 min)", l.meta.title),
            format!("course learn {id}"),
        );
    }
    if let Some(ex) = next_exercise(l, prog) {
        return next(
            format!(
                "{} {} (~{} min): {}",
                ex.meta.id, ex.meta.kind, ex.meta.minutes, ex.meta.task
            ),
            format!("course go {}   then   course check --watch", ex.meta.id),
        );
    }
    next(
        format!("{id} Prove: one unseen variant + 3 questions (~15 min)"),
        format!("course prove {id}"),
    )
}

fn due_lessons<'a>(cat: &'a Catalog, prog: &Progress, today: i64) -> Vec<&'a Lesson> {
    cat.lessons
        .iter()
        .filter(|l| {
            prog.skills.get(&l.meta.id).is_some_and(|r| {
                matches!(r.state, State::Learned | State::Mastered)
                    && r.review_due
                        .as_deref()
                        .and_then(date::parse)
                        .is_some_and(|d| d <= today)
            })
        })
        .collect()
}

fn due_count(cat: &Catalog, prog: &Progress) -> usize {
    let today = date::today();
    due_lessons(cat, prog, today).len()
        + prog
            .queue
            .iter()
            .filter(|q| date::parse(&q.due).is_some_and(|d| d <= today))
            .count()
}

fn next_action(cat: &Catalog, prog: &Progress) -> Next {
    if let Some((p, g)) = prog.gates.iter().find(|(_, g)| g.active.is_some()) {
        let left = g.active.as_ref().map_or(0, gate_minutes_left);
        return Next {
            label: format!("Phase {p} gate in progress ({left} min left)"),
            command: "course gate check --watch".into(),
        };
    }
    let due = due_count(cat, prog);
    if due > 0 {
        let n = due.min(RECALL_CAP);
        return Next {
            label: format!(
                "Recall: {n} review item{} (~{} min)",
                if n == 1 { "" } else { "s" },
                n + 1
            ),
            command: "course review".into(),
        };
    }
    if let Some(p) = gate_ready(cat, prog) {
        return Next {
            label: format!(
                "Phase {p} gate: {GATE_TASKS} unseen variants, {} min, no hints. Closes the phase.",
                gate_secs() / 60
            ),
            command: format!("course gate {p}"),
        };
    }
    match current_lesson(cat, prog) {
        Some(l) => step_for(l, prog),
        None => Next {
            label: "Every built lesson is learned. Keep reviews going; new lessons come next."
                .into(),
            command: "course cards".into(),
        },
    }
}

fn print_next(cat: &Catalog, prog: &Progress) {
    let n = next_action(cat, prog);
    println!("\n▶ Next up: {}\n  {}", n.label, n.command);
}

fn color(state: State) -> (&'static str, &'static str) {
    let c = match state {
        State::NotStarted => "\x1b[90m",
        State::Started => "\x1b[33m",
        State::Learned => "\x1b[34m",
        State::Mastered => "\x1b[32m",
        State::Fading => "\x1b[38;5;208m",
    };
    if std::env::var_os("NO_COLOR").is_some() {
        ("", "")
    } else {
        (c, "\x1b[0m")
    }
}

fn state_name(s: State) -> &'static str {
    match s {
        State::NotStarted => "not started",
        State::Started => "started",
        State::Learned => "learned",
        State::Mastered => "mastered",
        State::Fading => "fading",
    }
}

// ---------- navigation ----------

fn home(cat: &Catalog, prog: &Progress) {
    println!("RustDub course");
    if prog.last_seen_day.is_some_and(|d| d < date::today())
        && let Some(f) = &prog.focus
    {
        println!("Welcome back. Last time: {f}. `course resume` picks it up.");
    }
    let mut phases: Vec<u32> = cat.lessons.iter().map(|l| l.meta.phase).collect();
    phases.dedup();
    for p in phases {
        let ls: Vec<&Lesson> = cat.lessons.iter().filter(|l| l.meta.phase == p).collect();
        let done = ls.iter().filter(|l| is_done(prog, &l.meta.id)).count();
        let bar: String = (0..ls.len())
            .map(|i| if i < done { '█' } else { '░' })
            .collect();
        let mastered = if prog.gate_passed(p) {
            " · mastered"
        } else {
            ""
        };
        println!(
            "  Phase {p} {:<18} {bar} {done}/{} learned{mastered}",
            cat.phase_name(p),
            ls.len()
        );
    }
    println!("  Reviews due: {}", due_count(cat, prog));
    let left = prog
        .skills
        .values()
        .filter(|r| r.state == State::Started)
        .count();
    if left > 0 {
        println!("  Unfinished: {left}  (course left)");
    }
    print_next(cat, prog);
    if !prog.parked.is_empty() {
        println!("\nParked ideas (course park --clear to empty):");
        for p in &prog.parked {
            println!("  • {p}");
        }
    }
}

fn resume(root: &Path, cat: &Catalog, prog: &Progress) -> Result<(), String> {
    let Some(f) = prog.focus.as_deref() else {
        println!("Nothing to resume yet.");
        print_next(cat, prog);
        return Ok(());
    };
    if let Some((_, ex)) = cat.exercise(f) {
        println!(
            "You were on {} ({}, ~{} min): {}",
            ex.meta.id, ex.meta.kind, ex.meta.minutes, ex.meta.task
        );
        println!("File: {}", rel(root, &ex.dir.join("src/lib.rs")));
    } else {
        println!("You were on {f}.");
    }
    if let Some(c) = &prog.last_check {
        println!("Last check: {c}");
    }
    print_next(cat, prog);
    Ok(())
}

fn map(cat: &Catalog, prog: &Progress) {
    let mut phase = u32::MAX;
    for l in &cat.lessons {
        if l.meta.phase != phase {
            phase = l.meta.phase;
            let gate = match prog.gates.get(&phase) {
                Some(g) if g.passed.is_some() => "  · gate passed, mastered",
                Some(g) if g.active.is_some() => "  · gate in progress",
                _ if phase_lessons(cat, phase).len() >= GATE_TASKS => "  · gate not passed",
                _ => "",
            };
            println!("\nPhase {phase} {}{gate}", cat.phase_name(phase));
        }
        let st = prog.state(&l.meta.id);
        let (c, r) = color(st);
        let wk = if l.meta.week == 0 {
            "setup".to_string()
        } else {
            format!("wk {}", l.meta.week)
        };
        let done = l
            .exercises
            .iter()
            .filter(|e| prog.exercise_done(&l.meta.id, &e.meta.id))
            .count();
        let assisted = prog
            .skills
            .get(&l.meta.id)
            .map_or(0, |r| r.steps.practice.assisted.len());
        let assisted = if assisted > 0 {
            format!(" ({assisted} assisted)")
        } else {
            String::new()
        };
        println!(
            "  {c}●{r} {} {:<30} {:<8} {:<11} practice {done}/{}{assisted}",
            l.meta.id,
            l.meta.title,
            wk,
            state_name(st),
            l.exercises.len()
        );
    }
    println!(
        "\nLegend: grey not started · yellow started · blue learned · green mastered · orange fading"
    );
    if prog.recall_skips > 0 {
        println!("Recall items skipped so far: {}", prog.recall_skips);
    }
}

fn go(root: &Path, cat: &Catalog, prog: &mut Progress, id: &str) -> Result<(), String> {
    let skill = skill_of(id);
    let lesson = cat
        .lesson(skill)
        .ok_or_else(|| format!("No skill or exercise `{id}`. See `course map`."))?;
    for p in &lesson.meta.prereqs {
        if !is_done(prog, p) {
            println!("Note: uses {p} (not learned yet). Open it? course go {p}");
        }
    }
    if let Some((_, ex)) = cat.exercise(id) {
        prog.focus = Some(id.to_string());
        prog.start(skill).last_exercise = Some(id.to_string());
        println!(
            "{} · {} · ~{} min\n{}",
            ex.meta.id, ex.meta.kind, ex.meta.minutes, ex.meta.task
        );
        println!("\nOpen: {}", rel(root, &ex.dir.join("src/lib.rs")));
        println!("Then: course check --watch   (stuck? course hint)");
        return Ok(());
    }
    if skill != id {
        return Err(format!("No exercise `{id}`. See `course map`."));
    }
    prog.focus = Some(skill.to_string());
    let n = step_for(lesson, prog);
    println!(
        "{} {}\n\n▶ {}\n  {}",
        lesson.meta.id, lesson.meta.title, n.label, n.command
    );
    Ok(())
}

fn left(cat: &Catalog, prog: &Progress) {
    let mut started: Vec<(&String, u64, Option<&String>)> = prog
        .skills
        .iter()
        .filter(|(_, r)| matches!(r.state, State::Started | State::Fading))
        .map(|(id, r)| (id, r.touched, r.last_exercise.as_ref()))
        .collect();
    started.sort_by_key(|s| std::cmp::Reverse(s.1));
    if started.is_empty() {
        println!("Nothing left unfinished.");
    }
    for (id, _, last) in started {
        let title = cat.lesson(id).map_or("", |l| l.meta.title.as_str());
        let last = last.map(|e| format!(" · last: {e}")).unwrap_or_default();
        println!(
            "  {id} {title} ({}){last}   → course go {id}",
            state_name(prog.state(id))
        );
    }
}

// ---------- loop steps ----------

fn try_step(
    root: &Path,
    cat: &Catalog,
    prog: &mut Progress,
    arg: Option<&str>,
) -> Result<(), String> {
    let l = lesson_arg(cat, prog, arg)?;
    let id = l.meta.id.clone();
    println!(
        "Try {id} {}\nRun this broken program, read the error, guess the fix.",
        l.meta.title
    );
    println!("File: {}\n", rel(root, &l.try_dir.join("src/main.rs")));
    let (_, out) = check::cargo(root, &["run", "-q", "-p", &l.try_pkg]);
    println!("{}", check::first_failure(&out));
    let guess = quiz::line("\nYour guess at the fix (Enter to skip): ").unwrap_or_default();
    prog.focus = Some(id.clone());
    prog.start(&id).steps.try_ = Some(
        if guess.is_empty() {
            "no_guess"
        } else {
            "guessed"
        }
        .into(),
    );
    if !guess.is_empty() {
        prog.guesses.insert(id.clone(), guess);
        println!("\nSaved. Wrong guesses still help you remember.");
    }
    println!("\nThe fix: {}", l.meta.try_reveal);
    print_next(cat, prog);
    Ok(())
}

fn learn(cat: &Catalog, prog: &mut Progress, arg: Option<&str>) -> Result<(), String> {
    let l = lesson_arg(cat, prog, arg)?;
    let path = l.dir.join("learn.md");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (first, second) = text.split_once(SECOND_EXAMPLE).unwrap_or((&text, ""));
    println!("{}", first.trim_end());
    if l.meta.aquascope {
        println!("\nStuck on a borrow error later? course stuck");
    }
    println!("\n— Check question —");
    let result = quiz::ask(&l.meta.learn_check);
    let id = l.meta.id.clone();
    prog.focus = Some(id.clone());
    let rec = prog.start(&id);
    if result == Some(true) {
        rec.steps.learn_check = Some("pass".into());
    } else {
        rec.steps.learn_check = Some(if result.is_none() { "skipped" } else { "fail" }.into());
        if !second.trim().is_empty() {
            println!("\nAnother worked example (2 min):\n{}", second.trim());
        }
        prog.queue_tomorrow(&id, QKind::LearnCheck);
        println!("\nThis question comes back in tomorrow's Recall.");
    }
    print_next(cat, prog);
    Ok(())
}

enum Target<'a> {
    Exercise(&'a Lesson, &'a Exercise),
    Prove(&'a Lesson, &'a Variant),
}

fn practice_target<'a>(cat: &'a Catalog, prog: &Progress) -> Result<Target<'a>, String> {
    let focus = prog.focus.as_deref().unwrap_or("");
    if focus.starts_with("gate:") && prog.gates.values().any(|g| g.active.is_some()) {
        return Err(
            "A gate is in progress: it has no hints and is graded with `course gate check --watch`."
                .into(),
        );
    }
    if let Some(skill) = focus.strip_prefix("prove:") {
        let l = cat.lesson(skill).ok_or("Unknown prove focus.")?;
        let name = prog
            .skills
            .get(skill)
            .and_then(|r| r.active_variant.clone());
        if let Some(v) = name.and_then(|n| l.variants.iter().find(|v| v.name == n)) {
            return Ok(Target::Prove(l, v));
        }
    }
    if let Some((l, ex)) = cat.exercise(focus)
        && !prog.exercise_done(&l.meta.id, &ex.meta.id)
    {
        return Ok(Target::Exercise(l, ex));
    }
    let l = lesson_arg(cat, prog, None)?;
    next_exercise(l, prog)
        .map(|ex| Target::Exercise(l, ex))
        .ok_or_else(|| {
            format!(
                "No practice left in {}. Next: course prove {}",
                l.meta.id, l.meta.id
            )
        })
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
    let toml = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n# Standalone: not a member of the course workspace.\n[workspace]\n\n# Fixed lib name so hidden tests can `use variant::...`.\n[lib]\nname = \"variant\"\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
    );
    let mut toml = toml;
    if !v.meta.dependencies.is_empty() {
        toml.push_str("\n[dependencies]\n");
        for (krate, version) in &v.meta.dependencies {
            toml.push_str(&format!("{krate} = \"{version}\"\n"));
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
        },
    )
}

fn check(
    root: &Path,
    cat: &Catalog,
    prog: &mut Progress,
    id: Option<&str>,
    watch: bool,
) -> Result<(), String> {
    if let Some(id) = id
        && let Some(rest) = id.strip_prefix("prove-")
    {
        return check_prove_id(root, cat, rest, watch);
    }
    if let Some(id) = id {
        cat.exercise(id)
            .ok_or_else(|| format!("No exercise `{id}`. Ids look like 1.1-ex2."))?;
        prog.focus = Some(id.to_string());
    }
    loop {
        let target = practice_target(cat, prog)?;
        let (label, dir) = match &target {
            Target::Exercise(_, ex) => (ex.meta.id.clone(), ex.dir.clone()),
            Target::Prove(l, v) => (
                format!("{} prove ({})", l.meta.id, v.name),
                prove_dir(root, &l.meta.id, &v.name),
            ),
        };
        println!(
            "Checking {label} … ({})",
            rel(root, &dir.join("src/lib.rs"))
        );
        let verdict = match &target {
            Target::Exercise(_, ex) => check_exercise(root, ex),
            Target::Prove(_, v) => check_variant(root, &dir, v)?,
        };
        let finished = match verdict {
            Verdict::Fail { stage, first } => {
                let full = match &target {
                    Target::Exercise(_, ex) => format!("cargo test -p {}", ex.package),
                    Target::Prove(..) => format!(
                        "cargo test --manifest-path {}",
                        rel(root, &dir.join("Cargo.toml"))
                    ),
                };
                let help = if matches!(target, Target::Exercise(..)) {
                    " · stuck? course hint"
                } else {
                    ""
                };
                println!("✗ {stage}\n{first}\n(full output: {full}{help})");
                prog.last_check = Some(format!("{label}: failed {stage}"));
                false
            }
            Verdict::Pass => {
                prog.last_check = Some(format!("{label}: passed"));
                match target {
                    Target::Exercise(l, ex) => {
                        println!("PASS {}  code: {}", ex.meta.id, pass_code(&ex.meta.id));
                        exercise_passed(root, cat, prog, l, ex)
                    }
                    Target::Prove(l, v) => {
                        variant_passed(prog, l, v);
                        true
                    }
                }
            }
        };
        prog.save(root).map_err(|e| e.to_string())?;
        if !watch || finished {
            print_next(cat, prog);
            return Ok(());
        }
        wait_for_change(&dir);
    }
}

/// Returns true when the skill has no practice left (watch mode stops).
fn exercise_passed(
    root: &Path,
    _cat: &Catalog,
    prog: &mut Progress,
    l: &Lesson,
    ex: &Exercise,
) -> bool {
    let skill = l.meta.id.clone();
    let rec = prog.start(&skill);
    let assisted = rec.steps.practice.assisted.contains(&ex.meta.id);
    if !assisted && !rec.steps.practice.passed.contains(&ex.meta.id) {
        rec.steps.practice.passed.push(ex.meta.id.clone());
    }
    rec.last_exercise = Some(ex.meta.id.clone());
    println!(
        "✓ {} passed: Works + Clean{}",
        ex.meta.id,
        if assisted { " (assisted)" } else { "" }
    );
    prog.queue_tomorrow(
        &skill,
        QKind::Why {
            exercise: ex.meta.id.clone(),
        },
    );
    println!("  Why your fix works comes back tomorrow as a question.");
    match next_exercise(l, prog) {
        Some(n) => {
            prog.focus = Some(n.meta.id.clone());
            println!(
                "\nNext: {} · {} · ~{} min\n{}\nOpen: {}",
                n.meta.id,
                n.meta.kind,
                n.meta.minutes,
                n.meta.task,
                rel(root, &n.dir.join("src/lib.rs"))
            );
            false
        }
        None => {
            prog.focus = Some(skill);
            true
        }
    }
}

fn variant_passed(prog: &mut Progress, l: &Lesson, v: &Variant) {
    let id = l.meta.id.clone();
    println!("✓ Variant passes. Now 3 quick questions (need 2 of 3).");
    let pool = &l.meta.prove_questions;
    let start = prog.skills.get(&id).map_or(0, |r| r.prove_questions_used);
    let mut missed = Vec::new();
    for k in 0..3 {
        let idx = (start + k) % pool.len();
        if quiz::ask(&pool[idx]) != Some(true) {
            missed.push(idx);
        }
    }
    let today = date::today();
    let phase_mastered = prog.gate_passed(l.meta.phase);
    let rec = prog.start(&id);
    rec.prove_questions_used += 3;
    rec.variants_seen.push(v.name.clone());
    rec.active_variant = None;
    if missed.len() <= 1 {
        rec.state = if phase_mastered {
            State::Mastered
        } else {
            State::Learned
        };
        rec.steps.prove = Some("pass".into());
        rec.review_stage = 0;
        rec.review_due = Some(date::fmt(today + INTERVALS[0]));
        prog.queue
            .retain(|q| !(q.skill == id && q.kind == QKind::Variant));
        println!(
            "\n★ {id} {}. First review tomorrow, then +3, +7, +21, +60 days.",
            if phase_mastered {
                "mastered"
            } else {
                "learned"
            }
        );
    } else {
        rec.steps.prove = Some("fail".into());
        println!(
            "\n{}/3 right. {id} stays {}. A fresh variant and the missed questions come back next session.",
            3 - missed.len(),
            state_name(rec.state)
        );
        prog.queue_tomorrow(&id, QKind::Variant);
    }
    for idx in missed {
        prog.queue_tomorrow(&id, QKind::Prove { index: idx });
    }
    prog.focus = Some(id);
}

fn wait_for_change(dir: &Path) {
    let before = check::src_snapshot(dir);
    println!("Watching for saves… (Ctrl-C to stop)");
    while check::src_snapshot(dir) == before {
        std::thread::sleep(Duration::from_millis(500));
    }
    println!();
}

fn hint(root: &Path, cat: &Catalog, prog: &mut Progress, solution: bool) -> Result<(), String> {
    let (l, ex) = match practice_target(cat, prog)? {
        Target::Prove(l, _) => {
            return Err(format!(
                "Prove is the unassisted check, so it has no hints. Practice more first: course go {}",
                l.meta.id
            ));
        }
        Target::Exercise(l, ex) => (l, ex),
    };
    let used = prog.hints_used.get(&ex.meta.id).copied().unwrap_or(0);
    if solution || used >= ex.meta.hints.len() {
        let files = solution_files(root, ex);
        if files.is_empty() {
            return Err(format!("No solution found for {}.", ex.meta.id));
        }
        println!("Solution for {}:", ex.meta.id);
        for (dest, src) in &files {
            let text = fs::read_to_string(src).map_err(|e| format!("{}: {e}", src.display()))?;
            println!("\n── {} ──\n{text}", dest.display());
        }
        let skill = l.meta.id.clone();
        let rec = prog.start(&skill);
        if !rec.steps.practice.assisted.contains(&ex.meta.id) {
            rec.steps.practice.assisted.push(ex.meta.id.clone());
        }
        prog.queue_tomorrow(&skill, QKind::Variant);
        if let Some(earlier) = &ex.meta.interleaves {
            prog.queue_tomorrow(earlier, QKind::Variant);
        }
        println!(
            "Marked assisted (no penalty). A fresh {skill} variant waits in tomorrow's reviews."
        );
        return Ok(());
    }
    println!(
        "Hint {}/{} for {}: {}",
        used + 1,
        ex.meta.hints.len(),
        ex.meta.id,
        ex.meta.hints[used]
    );
    prog.hints_used.insert(ex.meta.id.clone(), used + 1);
    if used + 1 == ex.meta.hints.len() {
        println!("(Next hint shows the full solution.)");
    }
    Ok(())
}

fn prove(root: &Path, cat: &Catalog, prog: &mut Progress, arg: Option<&str>) -> Result<(), String> {
    let l = lesson_arg(cat, prog, arg)?;
    let id = l.meta.id.clone();
    let rec = prog.start(&id);
    let v = match rec.active_variant.clone() {
        Some(name) => l.variants.iter().find(|v| v.name == name),
        None => l
            .variants
            .iter()
            .find(|v| !rec.variants_seen.contains(&v.name)),
    };
    let Some(v) = v else {
        return Err(format!(
            "All {} variants of {id} are used. More come from the course runner (not built in this pilot).",
            l.variants.len()
        ));
    };
    let dir = prove_dir(root, &id, &v.name);
    if !dir.exists() {
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        make_crate(&dir, &name, v)?;
    }
    rec.active_variant = Some(v.name.clone());
    prog.focus = Some(format!("prove:{id}"));
    for p in &l.meta.prereqs {
        if !is_done(prog, p) {
            println!("Note: uses {p} (not learned yet). Open it? course go {p}");
        }
    }
    println!(
        "Prove {id}: unseen variant {}. No hints; tests are hidden.\n\n{}\n",
        v.name, v.meta.task
    );
    println!(
        "Open: {}\nThen: course check --watch",
        rel(root, &dir.join("src/lib.rs"))
    );
    Ok(())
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

// ---------- Phase gate (proof rule 2) ----------

const GATE_TASKS: usize = 3;
const GATE_MINUTES_PER_TASK: u64 = 20;
const GATE_TRIES_PER_DAY: usize = 3;

fn gate_secs() -> u64 {
    GATE_TASKS as u64 * GATE_MINUTES_PER_TASK * 60
}

fn gate_minutes_left(a: &GateAttempt) -> u64 {
    (a.started + gate_secs())
        .saturating_sub(date::now_secs())
        .div_ceil(60)
}

fn phase_lessons(cat: &Catalog, phase: u32) -> Vec<&Lesson> {
    cat.lessons
        .iter()
        .filter(|l| l.meta.phase == phase)
        .collect()
}

/// Phases with enough skills to have a gate, in order.
fn gate_phases(cat: &Catalog) -> Vec<u32> {
    let mut phases: Vec<u32> = cat.lessons.iter().map(|l| l.meta.phase).collect();
    phases.dedup();
    phases.retain(|&p| phase_lessons(cat, p).len() >= GATE_TASKS);
    phases
}

/// First phase whose skills are all learned but whose gate isn't passed yet.
fn gate_ready(cat: &Catalog, prog: &Progress) -> Option<u32> {
    gate_phases(cat).into_iter().find(|&p| {
        !prog.gate_passed(p)
            && phase_lessons(cat, p)
                .iter()
                .all(|l| is_done(prog, &l.meta.id))
    })
}

fn gate_dir(root: &Path, phase: u32, skill: &str, variant: &str) -> PathBuf {
    root.join("work").join(format!(
        "gate-{phase}-{}-{variant}",
        skill.replace('.', "-")
    ))
}

/// `candidates` holds one (skill, variant) per skill; takes `GATE_TASKS` of them starting at `offset`.
fn pick_gate_tasks(candidates: &[(String, String)], offset: usize) -> Vec<(String, String)> {
    if candidates.is_empty() {
        return Vec::new();
    }
    candidates
        .iter()
        .cycle()
        .skip(offset % candidates.len())
        .take(GATE_TASKS.min(candidates.len()))
        .cloned()
        .collect()
}

fn gate(root: &Path, cat: &Catalog, prog: &mut Progress, args: &[String]) -> Result<(), String> {
    let grading = args.iter().any(|a| a == "check");
    let watch = args.iter().any(|a| a == "--watch");
    let active = prog
        .gates
        .iter()
        .find(|(_, g)| g.active.is_some())
        .map(|(p, _)| *p);
    let phase = args
        .iter()
        .find_map(|a| a.parse::<u32>().ok())
        .or(active)
        .or_else(|| gate_ready(cat, prog))
        .or_else(|| gate_phases(cat).into_iter().find(|&p| !prog.gate_passed(p)))
        .ok_or("Every built phase gate is passed.")?;
    if let Some(p) = active
        && p != phase
    {
        return Err(format!(
            "Phase {p} gate is in progress. Finish it first: course gate check"
        ));
    }
    if active == Some(phase) {
        if expire_gate(prog, phase) {
            return Ok(());
        }
        if grading {
            return gate_check(root, cat, prog, phase, watch);
        }
        gate_status(root, cat, prog, phase);
        return Ok(());
    }
    if grading {
        return Err(format!(
            "No gate in progress. Start one: course gate {phase}"
        ));
    }
    gate_start(root, cat, prog, phase)
}

fn gate_start(root: &Path, cat: &Catalog, prog: &mut Progress, phase: u32) -> Result<(), String> {
    let ls = phase_lessons(cat, phase);
    if ls.len() < GATE_TASKS {
        return Err(format!(
            "Phase {phase} has {} skill(s); a gate needs {GATE_TASKS}.",
            ls.len()
        ));
    }
    if let Some(day) = prog.gates.get(&phase).and_then(|g| g.passed.clone()) {
        return Err(format!(
            "Phase {phase} is already mastered (gate passed {day})."
        ));
    }
    let today = date::fmt(date::today());
    let (tries_today, tries_total) = prog.gates.get(&phase).map_or((0, 0), |g| {
        (
            g.attempt_days.iter().filter(|d| **d == today).count(),
            g.attempt_days.len(),
        )
    });
    if tries_today >= GATE_TRIES_PER_DAY {
        return Err(format!(
            "{GATE_TRIES_PER_DAY} gate attempts today already. Try again tomorrow; course review meanwhile."
        ));
    }
    // Unseen: never used in Prove, a review variant, or an earlier gate attempt.
    let candidates: Vec<(String, String)> = ls
        .iter()
        .filter_map(|l| {
            let rec = prog.skills.get(&l.meta.id);
            l.variants
                .iter()
                .find(|v| {
                    rec.is_none_or(|r| {
                        !r.variants_seen.contains(&v.name)
                            && r.active_variant.as_ref() != Some(&v.name)
                    })
                })
                .map(|v| (l.meta.id.clone(), v.name.clone()))
        })
        .collect();
    if candidates.len() < GATE_TASKS {
        return Err(format!(
            "Only {} skill(s) in phase {phase} have an unseen variant left; a gate needs {GATE_TASKS}. More variants come from the course runner (not built in this pilot).",
            candidates.len()
        ));
    }
    // step by a full gate per attempt so retries cover other skills first
    let offset = usize::try_from(date::today()).unwrap_or(0) + tries_total * GATE_TASKS;
    let picks = pick_gate_tasks(&candidates, offset);
    println!(
        "Phase {phase} gate: {GATE_TASKS} unseen variants from different skills, {} min in total, no hints. Tests are hidden.",
        gate_secs() / 60
    );
    for (n, (skill, name)) in picks.iter().enumerate() {
        let v = cat
            .lesson(skill)
            .and_then(|l| l.variants.iter().find(|v| &v.name == name))
            .ok_or_else(|| format!("Variant {skill}/{name} not found."))?;
        let dir = gate_dir(root, phase, skill, name);
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let crate_name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        make_crate(&dir, &crate_name, v)?;
        prog.skills
            .entry(skill.clone())
            .or_default()
            .variants_seen
            .push(name.clone());
        println!(
            "\n{}. {skill}: {}\n   Open: {}",
            n + 1,
            v.meta.task,
            rel(root, &dir.join("src/lib.rs"))
        );
    }
    let g = prog.gates.entry(phase).or_default();
    g.attempt_days.push(today);
    g.active = Some(GateAttempt {
        started: date::now_secs(),
        tasks: picks
            .into_iter()
            .map(|(skill, variant)| GateTask {
                skill,
                variant,
                passed: false,
            })
            .collect(),
    });
    prog.focus = Some(format!("gate:{phase}"));
    println!(
        "\nGrade any time: course gate check --watch\nAttempt {}/{GATE_TRIES_PER_DAY} today. The clock is running.",
        tries_today + 1
    );
    Ok(())
}

/// Ends an attempt whose time is up. Returns true if it did.
fn expire_gate(prog: &mut Progress, phase: u32) -> bool {
    let Some(g) = prog.gates.get_mut(&phase) else {
        return false;
    };
    let Some(a) = &g.active else {
        return false;
    };
    if gate_minutes_left(a) > 0 {
        return false;
    }
    let passed = a.tasks.iter().filter(|t| t.passed).count();
    g.active = None;
    let today = date::fmt(date::today());
    let left =
        GATE_TRIES_PER_DAY.saturating_sub(g.attempt_days.iter().filter(|d| **d == today).count());
    println!(
        "✗ Time is up: {passed}/{GATE_TASKS} passed in {} min, so this attempt doesn't count.\nRetry with new variants: course gate {phase}  ({left} attempt(s) left today)",
        gate_secs() / 60
    );
    prog.focus = None;
    true
}

fn gate_status(root: &Path, cat: &Catalog, prog: &Progress, phase: u32) {
    let Some(a) = prog.gates.get(&phase).and_then(|g| g.active.as_ref()) else {
        return;
    };
    println!("Phase {phase} gate · {} min left", gate_minutes_left(a));
    for t in &a.tasks {
        let task = cat
            .lesson(&t.skill)
            .and_then(|l| l.variants.iter().find(|v| v.name == t.variant))
            .map_or("", |v| v.meta.task.as_str());
        println!(
            "  {} {}: {task}\n    {}",
            if t.passed { "✓" } else { "○" },
            t.skill,
            rel(
                root,
                &gate_dir(root, phase, &t.skill, &t.variant).join("src/lib.rs")
            )
        );
    }
    println!("Grade: course gate check --watch");
}

fn gate_check(
    root: &Path,
    cat: &Catalog,
    prog: &mut Progress,
    phase: u32,
    watch: bool,
) -> Result<(), String> {
    loop {
        if expire_gate(prog, phase) {
            return Ok(());
        }
        let tasks = prog
            .gates
            .get(&phase)
            .and_then(|g| g.active.as_ref())
            .map(|a| a.tasks.clone())
            .unwrap_or_default();
        let mut failing = Vec::new();
        for (i, t) in tasks.iter().enumerate() {
            if t.passed {
                println!("✓ {} passed", t.skill);
                continue;
            }
            let v = cat
                .lesson(&t.skill)
                .and_then(|l| l.variants.iter().find(|v| v.name == t.variant))
                .ok_or_else(|| format!("Variant {}/{} not found.", t.skill, t.variant))?;
            let dir = gate_dir(root, phase, &t.skill, &t.variant);
            println!(
                "Checking {} … ({})",
                t.skill,
                rel(root, &dir.join("src/lib.rs"))
            );
            match check_variant(root, &dir, v)? {
                Verdict::Pass => {
                    println!("✓ {} passes", t.skill);
                    if let Some(a) = prog.gates.get_mut(&phase).and_then(|g| g.active.as_mut()) {
                        a.tasks[i].passed = true;
                    }
                }
                Verdict::Fail { stage, first } => {
                    println!("✗ {stage}\n{first}");
                    failing.push(dir);
                }
            }
        }
        if failing.is_empty() {
            gate_pass(cat, prog, phase);
            prog.save(root).map_err(|e| e.to_string())?;
            print_next(cat, prog);
            return Ok(());
        }
        let left = prog
            .gates
            .get(&phase)
            .and_then(|g| g.active.as_ref())
            .map_or(0, gate_minutes_left);
        println!(
            "\n{}/{GATE_TASKS} pass · {left} min left",
            GATE_TASKS - failing.len()
        );
        prog.save(root).map_err(|e| e.to_string())?;
        if !watch {
            return Ok(());
        }
        wait_for_any(&failing);
    }
}

fn gate_pass(cat: &Catalog, prog: &mut Progress, phase: u32) {
    let today = date::today();
    let g = prog.gates.entry(phase).or_default();
    g.active = None;
    g.passed = Some(date::fmt(today));
    for l in phase_lessons(cat, phase) {
        let rec = prog.skills.entry(l.meta.id.clone()).or_default();
        // A fading skill stays orange until it is proved again; then it comes back as mastered.
        if rec.state == State::Fading {
            continue;
        }
        rec.state = State::Mastered;
        if rec.review_due.is_none() {
            rec.review_stage = 0;
            rec.review_due = Some(date::fmt(today + INTERVALS[0]));
        }
    }
    prog.focus = None;
    println!(
        "\n★ Phase {phase} mastered. Reviews keep it honest: a failed review turns a skill orange again."
    );
}

fn wait_for_any(dirs: &[PathBuf]) {
    let snap = || {
        dirs.iter()
            .map(|d| check::src_snapshot(d))
            .collect::<Vec<_>>()
    };
    let before = snap();
    println!("Watching for saves… (Ctrl-C to stop)");
    while snap() == before {
        std::thread::sleep(Duration::from_millis(500));
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::{pass_code, pick_gate_tasks};

    #[test]
    fn pass_codes_are_stable() {
        // site/build.js and the page only copy these strings, so this pins the format.
        assert_eq!(pass_code("setup"), pass_code("setup"));
        assert_ne!(pass_code("1.1-ex1"), pass_code("1.1-ex2"));
        let c = pass_code("1.1-ex1");
        assert!(c.starts_with("1.1-ex1-") && c.len() == "1.1-ex1-".len() + 4);
    }

    #[test]
    fn gate_picks_distinct_skills_and_wraps() {
        let c: Vec<(String, String)> = ["1.1", "1.2", "1.3", "1.4"]
            .iter()
            .map(|s| ((*s).to_string(), "a".to_string()))
            .collect();
        let skills = |o| {
            pick_gate_tasks(&c, o)
                .into_iter()
                .map(|(s, _)| s)
                .collect::<Vec<_>>()
        };
        assert_eq!(skills(0), ["1.1", "1.2", "1.3"]);
        assert_eq!(skills(3), ["1.4", "1.1", "1.2"]);
        assert_eq!(skills(9), ["1.2", "1.3", "1.4"]);
        assert!(pick_gate_tasks(&[], 5).is_empty());
    }
}

// ---------- Recall ----------

fn review(cat: &Catalog, prog: &mut Progress) {
    let today = date::today();
    let decays = due_lessons(cat, prog, today);
    let (due, rest): (Vec<QueueItem>, Vec<QueueItem>) = std::mem::take(&mut prog.queue)
        .into_iter()
        .partition(|q| date::parse(&q.due).is_some_and(|d| d <= today));
    prog.queue = rest;
    let total = (decays.len() + due.len()).min(RECALL_CAP);
    if total == 0 {
        println!("Nothing due.");
        print_next(cat, prog);
        return;
    }
    println!(
        "Recall: {total} item(s), about {} min. Type s to skip any item.",
        total + 1
    );
    let mut n = 0;
    for l in decays.into_iter().take(RECALL_CAP) {
        n += 1;
        println!("\n[{n}/{total}] {} {}: review", l.meta.id, l.meta.title);
        decay_review(l, prog, today);
    }
    for item in due {
        if n == RECALL_CAP {
            prog.queue.push(item);
            continue;
        }
        n += 1;
        println!("\n[{n}/{total}] {}", item.skill);
        if let Some(back) = queued_review(cat, prog, &item) {
            prog.queue.push(back);
        }
    }
    println!("\nRecall done.");
    print_next(cat, prog);
}

fn decay_review(l: &Lesson, prog: &mut Progress, today: i64) {
    let id = l.meta.id.clone();
    let stage = prog.skills.get(&id).map_or(0, |r| r.review_stage);
    let q = &l.meta.review[stage % l.meta.review.len()];
    let result = quiz::ask(q);
    if result.is_none() {
        prog.recall_skips += 1;
    }
    let rec = prog.start(&id);
    match result {
        None => rec.steps.recall = Some("skipped".into()),
        Some(true) => {
            quiz::explain(q);
            rec.steps.recall = Some("pass".into());
            rec.review_stage += 1;
            rec.review_due = INTERVALS
                .get(rec.review_stage)
                .map(|d| date::fmt(today + d));
        }
        Some(false) => {
            quiz::explain(q);
            rec.steps.recall = Some("fail".into());
            rec.state = State::Fading;
            rec.review_due = None;
            println!("{id} is now fading (orange). Prove it on a fresh variant: course prove {id}");
            prog.queue_tomorrow(&id, QKind::Variant);
        }
    }
}

/// Asks one queued item. Returns the item to put back (skipped or failed).
fn queued_review(cat: &Catalog, prog: &mut Progress, item: &QueueItem) -> Option<QueueItem> {
    let l = cat.lesson(&item.skill)?;
    let q = match &item.kind {
        QKind::Variant => {
            println!(
                "Prove {} on a fresh variant when ready: course prove {}",
                item.skill, item.skill
            );
            return None;
        }
        QKind::LearnCheck => &l.meta.learn_check,
        QKind::Prove { index } => l.meta.prove_questions.get(*index)?,
        QKind::Why { exercise } => {
            println!("Last time you solved {exercise}. Why did your fix work?");
            &l.exercises
                .iter()
                .find(|e| &e.meta.id == exercise)?
                .meta
                .why
        }
    };
    let result = quiz::ask(q);
    let rec = prog.start(&item.skill);
    match result {
        None => {
            rec.steps.recall = Some("skipped".into());
            prog.recall_skips += 1;
            Some(item.clone())
        }
        Some(true) => {
            quiz::explain(q);
            rec.steps.recall = Some("pass".into());
            None
        }
        Some(false) => {
            quiz::explain(q);
            rec.steps.recall = Some("fail".into());
            Some(QueueItem {
                due: date::fmt(date::today() + 1),
                ..item.clone()
            })
        }
    }
}

// ---------- extras ----------

fn cards(cat: &Catalog, prog: &Progress, skill: Option<&str>, read: bool) -> Result<(), String> {
    let lessons: Vec<&Lesson> = match skill {
        Some(s) => vec![cat.lesson(s).ok_or_else(|| format!("No skill `{s}`."))?],
        None => {
            let touched: Vec<&Lesson> = cat
                .lessons
                .iter()
                .filter(|l| prog.state(&l.meta.id) != State::NotStarted)
                .collect();
            if touched.is_empty() {
                cat.lessons.iter().take(1).collect()
            } else {
                touched
            }
        }
    };
    if read {
        for l in &lessons {
            println!("\n{} {}", l.meta.id, l.meta.title);
            for c in &l.meta.cards {
                println!("  • {} — {}", c.front, c.back);
            }
        }
        println!(
            "\n(Reading mode doesn't count as review; rereading is weak practice. Try `course cards` without --read.)"
        );
        return Ok(());
    }
    let (mut got, mut total) = (0, 0);
    'outer: for l in &lessons {
        for c in &l.meta.cards {
            println!("\n[{}] {}", l.meta.id, c.front);
            if quiz::line("(think of the answer, then Enter; s to stop) ").is_none_or(|a| a == "s")
            {
                break 'outer;
            }
            println!("→ {}", c.back);
            total += 1;
            if quiz::line("Did you recall it? y/n: ").is_some_and(|a| a.starts_with('y')) {
                got += 1;
            }
        }
    }
    println!("\n{got}/{total} recalled.");
    Ok(())
}

fn park(prog: &mut Progress, words: &[String]) -> Result<(), String> {
    if words.first().is_some_and(|w| w == "--clear") {
        prog.parked.clear();
        println!("Parked list cleared.");
        return Ok(());
    }
    let idea = words.join(" ");
    if idea.trim().is_empty() {
        return Err("Usage: course park \"your idea\"".into());
    }
    prog.parked.push(idea);
    println!("Parked. It shows on the home screen; back to work.");
    Ok(())
}

fn stuck(root: &Path, cat: &Catalog, prog: &Progress) {
    println!(
        "Aquascope draws what the borrow checker sees: who owns each value, and when borrows start and end."
    );
    println!("1. Open https://cel.cs.brown.edu/aquascope/");
    println!("2. Paste the function that fails, choose \"Interpret\" or \"Permissions\".");
    if let Ok(Target::Exercise(_, ex)) = practice_target(cat, prog) {
        println!(
            "Your current file: {}",
            rel(root, &ex.dir.join("src/lib.rs"))
        );
    }
    println!("Still stuck after the diagram? course hint");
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
    if ok {
        println!("PASS setup  code: {}", pass_code("setup"));
        Ok(())
    } else {
        Err("Fix the ✗ items: rustup component add clippy rustfmt".into())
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
        if l.meta.cards.len() != 5 {
            bad.push(format!(
                "{id}: needs 5 flashcards, has {}",
                l.meta.cards.len()
            ));
        }
        if l.variants.len() < 3 {
            bad.push(format!("{id}: needs 3 variants, has {}", l.variants.len()));
        }
        let (ok, _) = check::cargo(root, &["run", "-q", "-p", &l.try_pkg]);
        println!("{} {id} try fails as intended", if ok { "✗" } else { "✓" });
        if ok {
            bad.push(format!("{id} try: runs cleanly but should fail"));
        }
        for ex in &l.exercises {
            let stub_fails = matches!(check_exercise(root, ex), Verdict::Fail { .. });
            let files = solution_files(root, ex);
            if files.is_empty() {
                bad.push(format!("{}: no solution in runner/solutions", ex.meta.id));
                continue;
            }
            let originals: Vec<(PathBuf, Option<Vec<u8>>)> = files
                .iter()
                .map(|(dest, _)| (ex.dir.join(dest), fs::read(ex.dir.join(dest)).ok()))
                .collect();
            for (dest, src) in &files {
                let to = ex.dir.join(dest);
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                check::copy_fresh(src, &to).map_err(|e| e.to_string())?;
            }
            let sol_verdict = check_exercise(root, ex);
            for (path, original) in originals {
                match original {
                    Some(bytes) => fs::write(&path, bytes).map_err(|e| e.to_string())?,
                    None => fs::remove_file(&path).map_err(|e| e.to_string())?,
                }
            }
            report(&mut bad, &ex.meta.id, stub_fails, sol_verdict);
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
        "course              home: one next step, progress, reviews due
course resume       reopen where you left off
course map          every skill and its state
course go <id>      jump to a skill (1.2) or exercise (1.2-ex3); never blocked
course left         started but unfinished, newest first
course try [id]     Try step: run broken code, guess the fix
course learn [id]   Learn step: short lesson + check question
course check [id]   check an exercise (prints its pass code when it passes) (--watch reruns on save; --all checks everything)
course hint         next hint; last hint is the solution (--solution jumps there)
course prove [id]   Prove step: unseen variant + 3 questions
course gate [phase] phase gate: 3 unseen variants, 60 min, no hints
                    (course gate check grades it; --watch reruns on save)
course review       Recall: due review items (max {RECALL_CAP})
course cards [id]   flashcards (--read for reading mode, doesn't count)
course park \"...\"   park a distracting idea (--clear to empty)
course stuck        open the ownership visualizer
course doctor       check the toolchain
course verify       author check of all content
course export       JSON for the web page build (site/build.js)"
    );
}
