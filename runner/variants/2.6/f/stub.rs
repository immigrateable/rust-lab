//! Prove 2.6 (variant f)

use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Group {
    pub name: String,
    parent: RefCell<Weak<Group>>,
    children: RefCell<Vec<Rc<Group>>>,
}

impl Group {
    /// A group with no parent and no children.
    pub fn new(name: &str) -> Rc<Group> {
        todo!("{name}")
    }

    /// `child` becomes the last child of `parent`, and its parent is `parent`.
    pub fn adopt(parent: &Rc<Group>, child: &Rc<Group>) {
        todo!("{} {}", parent.name, child.name)
    }

    /// The parent's name, or None when there is none or it was dropped.
    pub fn parent_name(&self) -> Option<String> {
        todo!("{:?}", self.parent.borrow().upgrade().is_some())
    }

    /// Names from the topmost living ancestor down to this group, joined by "/".
    pub fn path(&self) -> String {
        todo!()
    }

    /// The children's names, in the order they were adopted.
    pub fn child_names(&self) -> Vec<String> {
        todo!("{}", self.children.borrow().len())
    }
}
