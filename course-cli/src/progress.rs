//! Learner state in `.course/progress.json`. No locked state exists.

use crate::date;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    NotStarted,
    Started,
    Learned,
    Mastered,
    Fading,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Practice {
    pub passed: Vec<String>,
    pub assisted: Vec<String>,
}

/// Latest result of each loop step for one skill.
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Steps {
    pub recall: Option<String>,
    #[serde(rename = "try")]
    pub try_: Option<String>,
    pub learn_check: Option<String>,
    pub practice: Practice,
    pub prove: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct SkillRec {
    pub state: State,
    pub steps: Steps,
    #[serde(default)]
    pub last_exercise: Option<String>,
    #[serde(default)]
    pub review_due: Option<String>,
    #[serde(default)]
    pub review_stage: usize,
    #[serde(default)]
    pub variants_seen: Vec<String>,
    #[serde(default)]
    pub active_variant: Option<String>,
    #[serde(default)]
    pub prove_questions_used: usize,
    #[serde(default)]
    pub touched: u64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum QKind {
    /// Learn-step check question that was missed.
    LearnCheck,
    /// Delayed "why does this fix work?" for a passed exercise.
    Why { exercise: String },
    /// A missed Prove question.
    Prove { index: usize },
    /// Prove the skill again on a fresh variant.
    Variant,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct QueueItem {
    pub skill: String,
    #[serde(flatten)]
    pub kind: QKind,
    pub due: String,
}

/// One variant in a gate attempt.
#[derive(Serialize, Deserialize, Clone)]
pub struct GateTask {
    pub skill: String,
    pub variant: String,
    pub passed: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GateAttempt {
    /// Unix seconds; the attempt counts only if every task passes before the deadline.
    pub started: u64,
    pub tasks: Vec<GateTask>,
}

/// Phase gate (proof rule 2).
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct GateRec {
    pub passed: Option<String>,
    /// Day of each attempt (YYYY-MM-DD), for the 3-per-day limit.
    pub attempt_days: Vec<String>,
    pub active: Option<GateAttempt>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Progress {
    #[serde(default)]
    pub skills: BTreeMap<String, SkillRec>,
    #[serde(default)]
    pub queue: Vec<QueueItem>,
    #[serde(default)]
    pub focus: Option<String>,
    #[serde(default)]
    pub last_check: Option<String>,
    #[serde(default)]
    pub last_seen_day: Option<i64>,
    #[serde(default)]
    pub parked: Vec<String>,
    #[serde(default)]
    pub hints_used: BTreeMap<String, usize>,
    #[serde(default)]
    pub guesses: BTreeMap<String, String>,
    #[serde(default)]
    pub recall_skips: usize,
    #[serde(default)]
    pub gates: BTreeMap<u32, GateRec>,
}

impl Progress {
    pub fn load(root: &Path) -> Self {
        std::fs::read_to_string(root.join(".course/progress.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        let dir = root.join(".course");
        std::fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(dir.join("progress.json"), json)
    }

    pub fn state(&self, skill: &str) -> State {
        self.skills
            .get(skill)
            .map_or(State::NotStarted, |r| r.state)
    }

    /// Record for `skill`, marking it started and touched now.
    pub fn start(&mut self, skill: &str) -> &mut SkillRec {
        let rec = self.skills.entry(skill.to_string()).or_default();
        if rec.state == State::NotStarted {
            rec.state = State::Started;
        }
        rec.touched = date::now_secs();
        rec
    }

    /// Queue an item for tomorrow unless the same item is already queued.
    pub fn queue_tomorrow(&mut self, skill: &str, kind: QKind) {
        if self
            .queue
            .iter()
            .any(|q| q.skill == skill && q.kind == kind)
        {
            return;
        }
        self.queue.push(QueueItem {
            skill: skill.to_string(),
            kind,
            due: date::fmt(date::today() + 1),
        });
    }

    pub fn gate_passed(&self, phase: u32) -> bool {
        self.gates.get(&phase).is_some_and(|g| g.passed.is_some())
    }

    pub fn exercise_done(&self, skill: &str, ex: &str) -> bool {
        self.skills.get(skill).is_some_and(|r| {
            r.steps.practice.passed.iter().any(|e| e == ex)
                || r.steps.practice.assisted.iter().any(|e| e == ex)
        })
    }
}
