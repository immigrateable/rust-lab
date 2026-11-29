//! Loads lesson content from `lessons/` and hidden variants from `runner/variants/`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize, Clone, Default)]
pub struct Question {
    pub q: String,
    #[serde(default)]
    pub code: String,
    pub options: Vec<String>,
    pub answer: usize,
    #[serde(default)]
    pub explain: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Card {
    pub front: String,
    pub back: String,
}

#[derive(Deserialize, Serialize)]
pub struct LessonMeta {
    pub id: String,
    pub title: String,
    pub phase: u32,
    pub week: u32,
    #[serde(default)]
    pub prereqs: Vec<String>,
    #[serde(default)]
    pub aquascope: bool,
    /// A phase project: only a brief (learn.md) and exercise crates (milestones). No Try,
    /// questions, cards or Prove variants.
    #[serde(default)]
    pub project: bool,
    #[serde(default)]
    pub try_reveal: String,
    #[serde(default)]
    pub learn_check: Question,
    #[serde(default)]
    pub review: Vec<Question>,
    #[serde(default)]
    pub prove_questions: Vec<Question>,
    #[serde(default)]
    pub cards: Vec<Card>,
}

/// Extra targets an exercise or variant is checked on.
#[derive(Deserialize, Serialize, Default)]
pub struct Targets {
    /// Also build the library for these targets, e.g. "wasm32-unknown-unknown".
    #[serde(default)]
    pub targets: Vec<String>,
    /// Also run the tests on wasm32 through wasm-bindgen-test-runner (Node).
    #[serde(default)]
    pub wasm_tests: bool,
}

#[derive(Deserialize, Serialize)]
pub struct ExerciseMeta {
    pub id: String,
    pub kind: String,
    pub minutes: u32,
    pub task: String,
    #[serde(default)]
    pub hints: Vec<String>,
    pub why: Question,
    #[serde(default)]
    pub banned: Vec<String>,
    #[serde(default)]
    pub must_not_compile: Vec<String>,
    /// Text that must appear in `src/` (e.g. a `#[cfg(feature = ...)]`).
    #[serde(default)]
    pub required: Vec<String>,
    /// Also run the tests with each of these features on.
    #[serde(default)]
    pub test_features: Vec<String>,
    /// Minimum cargo-mutants score (%) for the learner's own tests: the Tested check.
    #[serde(default)]
    pub mutants_min: Option<u32>,
    /// Earlier skill this unlabelled item practises (interleaving). Never shown to the learner.
    #[serde(default)]
    pub interleaves: Option<String>,
    /// Exercises this crate depends on by path (a project built on an earlier one). `verify`
    /// puts their solutions in place too.
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(flatten)]
    pub targets: Targets,
}

#[derive(Deserialize, Serialize)]
pub struct VariantMeta {
    pub task: String,
    #[serde(default)]
    pub banned: Vec<String>,
    #[serde(default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub mutants_min: Option<u32>,
    #[serde(default)]
    pub test_features: Vec<String>,
    /// Extra crates for the generated prove crate, name -> version.
    #[serde(default)]
    pub dependencies: BTreeMap<String, String>,
    /// `[features]` of the generated prove crate, name -> what it enables.
    #[serde(default)]
    pub features: BTreeMap<String, Vec<String>>,
    /// Features of the testkit dev-dependency, e.g. ["tauri"].
    #[serde(default)]
    pub testkit_features: Vec<String>,
    #[serde(flatten)]
    pub targets: Targets,
}

pub struct Exercise {
    pub meta: ExerciseMeta,
    pub package: String,
    pub dir: PathBuf,
}

pub struct Variant {
    pub name: String,
    pub dir: PathBuf,
    pub meta: VariantMeta,
}

pub struct Lesson {
    pub meta: LessonMeta,
    pub dir: PathBuf,
    /// None for a project, which has no Try.
    pub try_pkg: Option<String>,
    pub try_dir: PathBuf,
    pub exercises: Vec<Exercise>,
    pub variants: Vec<Variant>,
}

#[derive(Deserialize, Default)]
struct CourseToml {
    #[serde(default)]
    phases: BTreeMap<String, String>,
}

pub struct Catalog {
    pub lessons: Vec<Lesson>,
    pub phases: BTreeMap<String, String>,
}

impl Catalog {
    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.iter().find(|l| l.meta.id == id)
    }

    pub fn exercise(&self, id: &str) -> Option<(&Lesson, &Exercise)> {
        self.lessons
            .iter()
            .find_map(|l| l.exercises.iter().find(|e| e.meta.id == id).map(|e| (l, e)))
    }
}

fn read(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn parse<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, String> {
    toml::from_str(&read(p)?).map_err(|e| format!("{}: {e}", p.display()))
}

fn subdirs(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(p)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

pub fn package_name(crate_dir: &Path) -> Result<String, String> {
    let t: toml::Table = parse(&crate_dir.join("Cargo.toml"))?;
    t.get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .map(str::to_string)
        .ok_or_else(|| format!("{}: no package.name", crate_dir.display()))
}

fn id_key(id: &str) -> Vec<u32> {
    id.split('.').filter_map(|p| p.parse().ok()).collect()
}

fn check_question(q: &Question, where_: &str) -> Result<(), String> {
    if q.answer >= q.options.len() {
        return Err(format!("{where_}: answer index out of range in `{}`", q.q));
    }
    Ok(())
}

pub fn load(root: &Path) -> Result<Catalog, String> {
    let course: CourseToml = parse(&root.join("course.toml"))?;
    let mut lessons = Vec::new();
    for dir in subdirs(&root.join("lessons")) {
        let meta: LessonMeta = parse(&dir.join("lesson.toml"))?;
        let where_ = format!("lesson {}", meta.id);
        if !meta.project && (meta.review.is_empty() || meta.prove_questions.len() < 3) {
            return Err(format!(
                "{where_}: needs ≥ 1 review and ≥ 3 prove questions"
            ));
        }
        for q in meta.review.iter().chain(&meta.prove_questions) {
            check_question(q, &where_)?;
        }
        if !meta.project {
            check_question(&meta.learn_check, &where_)?;
            if meta.try_reveal.trim().is_empty() {
                return Err(format!("{where_}: needs try_reveal"));
            }
        }
        let mut try_dir = PathBuf::new();
        let mut exercises = Vec::new();
        for c in subdirs(&dir.join("crates")) {
            if c.file_name().is_some_and(|n| n == "try") {
                try_dir = c;
                continue;
            }
            let em: ExerciseMeta = parse(&c.join("exercise.toml"))?;
            check_question(&em.why, &em.id)?;
            exercises.push(Exercise {
                package: package_name(&c)?,
                meta: em,
                dir: c,
            });
        }
        if (try_dir.as_os_str().is_empty() && !meta.project) || exercises.is_empty() {
            return Err(format!("{where_}: needs crates/try and ≥ 1 exercise"));
        }
        let mut variants = Vec::new();
        for v in subdirs(&root.join("runner/variants").join(&meta.id)) {
            variants.push(Variant {
                name: v
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                meta: parse(&v.join("variant.toml"))?,
                dir: v,
            });
        }
        lessons.push(Lesson {
            try_pkg: if meta.project {
                None
            } else {
                Some(package_name(&try_dir)?)
            },
            try_dir,
            meta,
            dir,
            exercises,
            variants,
        });
    }
    lessons.sort_by_key(|l| id_key(&l.meta.id));
    Ok(Catalog {
        lessons,
        phases: course.phases,
    })
}
