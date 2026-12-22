//! Used by exercise 5. You don't need to understand this file yet.
//! `Rc` and `RefCell` come up in stage 12.

use std::{cell::RefCell, rc::Rc};

pub type Log = Rc<RefCell<Vec<&'static str>>>;

/// Writes its own name to the log when dropped.
pub struct Resource {
    name: &'static str,
    log: Log,
}

impl Resource {
    pub fn new(name: &'static str, log: &Log) -> Self {
        Self {
            name,
            log: Rc::clone(log),
        }
    }
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}
