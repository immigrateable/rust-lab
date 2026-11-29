//! 2.6-ex3 · Fix the bug
//!
//! Two bugs: first a compile error, then a panic when the tests run.

use std::cell::RefCell;
use std::rc::Rc;

/// A log that several players share and write to.
pub type Log = Rc<RefCell<Vec<String>>>;

pub fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

pub struct Player {
    name: String,
    log: Log,
}

impl Player {
    pub fn new(name: &str, log: &Log) -> Self {
        Player {
            name: name.to_string(),
            log: Rc::clone(log),
        }
    }

    /// Appends "name: text".
    pub fn say(&self, text: &str) {
        self.log.borrow_mut().push(format!("{}: {text}", self.name));
    }

    /// The newest line in the log, whoever wrote it.
    pub fn last(&self) -> Option<&String> {
        self.log.borrow().last()
    }

    /// Appends "name said N", where N is how many "name: ..." lines are in the log.
    pub fn tally(&self) {
        let log = self.log.borrow();
        let prefix = format!("{}: ", self.name);
        let n = log.iter().filter(|l| l.starts_with(&prefix)).count();
        self.log.borrow_mut().push(format!("{} said {n}", self.name));
    }
}
