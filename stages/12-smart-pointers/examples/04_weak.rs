use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Strong {
    name: &'static str,
    other: RefCell<Option<Rc<Strong>>>,
}

struct Child {
    name: &'static str,
    parent: RefCell<Weak<Child>>,
}

impl Drop for Strong {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

fn main() {
    println!("-- cycle with Rc");
    {
        let a = Rc::new(Strong {
            name: "a",
            other: RefCell::new(None),
        });
        let b = Rc::new(Strong {
            name: "b",
            other: RefCell::new(Some(Rc::clone(&a))),
        });
        *a.other.borrow_mut() = Some(Rc::clone(&b));
        println!("owners of a: {}", Rc::strong_count(&a));
    }
    println!("nothing was dropped: that is the leak");

    println!("-- with Weak");
    {
        let parent = Rc::new(Child {
            name: "parent",
            parent: RefCell::new(Weak::new()),
        });
        let child = Rc::new(Child {
            name: "child",
            parent: RefCell::new(Rc::downgrade(&parent)),
        });
        println!("owners of parent: {}", Rc::strong_count(&parent));
        if let Some(parent) = child.parent.borrow().upgrade() {
            println!("the parent of child is {}", parent.name);
        }
    }
}
