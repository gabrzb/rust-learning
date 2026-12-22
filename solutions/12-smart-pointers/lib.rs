//! Solutions for stage 12.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub enum Expression {
    Number(i64),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}

// The method call follows the `Box` by itself.
impl Expression {
    pub fn evaluate(&self) -> i64 {
        match self {
            Expression::Number(n) => *n,
            Expression::Add(a, b) => a.evaluate() + b.evaluate(),
            Expression::Multiply(a, b) => a.evaluate() * b.evaluate(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Tree {
    root: Option<Box<Branch>>,
}

#[derive(Debug)]
struct Branch {
    value: i32,
    left: Option<Box<Branch>>,
    right: Option<Box<Branch>>,
}

impl Tree {
    // `slot` always points to the place where the value should be. When it is
    // empty, the new branch goes there.
    pub fn insert(&mut self, value: i32) -> bool {
        let mut slot = &mut self.root;
        while let Some(branch) = slot {
            if value == branch.value {
                return false;
            }
            slot = if value < branch.value {
                &mut branch.left
            } else {
                &mut branch.right
            };
        }

        *slot = Some(Box::new(Branch {
            value,
            left: None,
            right: None,
        }));
        true
    }

    pub fn contains(&self, value: i32) -> bool {
        let mut slot = &self.root;
        while let Some(branch) = slot {
            if value == branch.value {
                return true;
            }
            slot = if value < branch.value {
                &branch.left
            } else {
                &branch.right
            };
        }
        false
    }
}

pub struct Window {
    pub document: Rc<String>,
}

pub fn open_windows(document: &Rc<String>, count: usize) -> Vec<Window> {
    (0..count)
        .map(|_| Window {
            document: Rc::clone(document),
        })
        .collect()
}

#[derive(Default)]
pub struct Log {
    messages: RefCell<Vec<String>>,
}

impl Log {
    pub fn write(&self, message: &str) {
        self.messages.borrow_mut().push(message.to_string());
    }

    // `RefCell::take` swaps the content for the default value, an empty `Vec`.
    pub fn take(&self) -> Vec<String> {
        self.messages.take()
    }
}

pub struct Folder {
    name: String,
    parent: RefCell<Weak<Folder>>,
    children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    pub fn new(name: &str) -> Rc<Folder> {
        Rc::new(Folder {
            name: name.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn create_in(parent: &Rc<Folder>, name: &str) -> Rc<Folder> {
        let folder = Folder::new(name);
        *folder.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(Rc::clone(&folder));
        folder
    }

    // Without a parent, or if it was already dropped, the path starts here.
    pub fn path(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }

    pub fn child_count(&self) -> usize {
        self.children.borrow().len()
    }
}
