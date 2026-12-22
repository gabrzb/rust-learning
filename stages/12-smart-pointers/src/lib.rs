//! Exercises on smart pointers. Replace each `todo!()` with your solution.
#![allow(unused_variables, dead_code)] // they are only used once you solve them

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Exercise 1: an arithmetic expression. Calculate its value.
/// `Add(Number(1), Multiply(Number(2), Number(3)))` is worth 7.
pub enum Expression {
    Number(i64),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}

impl Expression {
    pub fn evaluate(&self) -> i64 {
        todo!()
    }
}

/// Exercise 2: a binary search tree. Smaller values go to the left, and larger
/// ones to the right.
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
    /// Insert the value and return `true`, or `false` if it was already there.
    /// A `&mut Option<Box<Branch>>` that goes down the tree solves it with a
    /// loop.
    pub fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    pub fn contains(&self, value: i32) -> bool {
        todo!()
    }
}

/// Exercise 3: a document open in several windows. All of them show the same
/// text, without copies.
pub struct Window {
    pub document: Rc<String>,
}

/// Open `count` windows on the document.
pub fn open_windows(document: &Rc<String>, count: usize) -> Vec<Window> {
    todo!()
}

/// Exercise 4: a log that accepts messages through `&self`.
#[derive(Default)]
pub struct Log {
    messages: RefCell<Vec<String>>,
}

impl Log {
    pub fn write(&self, message: &str) {
        todo!()
    }

    /// Give back everything written so far and leave the log empty.
    pub fn take(&self) -> Vec<String> {
        todo!()
    }
}

/// Exercise 5: folders in which each one knows its parent. Dropping the root
/// must free everything.
pub struct Folder {
    name: String,
    parent: RefCell<Weak<Folder>>,
    children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    pub fn new(name: &str) -> Rc<Folder> {
        todo!()
    }

    /// Create a folder inside `parent`, connect both and return the new one.
    pub fn create_in(parent: &Rc<Folder>, name: &str) -> Rc<Folder> {
        todo!()
    }

    /// The names from the root to here, separated by `/`.
    pub fn path(&self) -> String {
        todo!()
    }

    pub fn child_count(&self) -> usize {
        todo!()
    }
}
