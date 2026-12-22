# Weak

If two `Rc`s point to each other, neither counter reaches zero. The memory is never freed, even after your variables are gone:

![Two nodes that point to each other keep both counters above zero; with Weak on one side, the cycle opens](diagrams/cycle.excalidraw.svg)

It isn't unsafe, since nobody reads freed memory, but it is a leak. The classic case is a tree in which the parent points to the children and each child points to the parent.

`Weak<T>` is a pointer that **doesn't count as an owner**:

```rust
use std::rc::{Rc, Weak};

let strong = Rc::new(String::from("data"));
let weak: Weak<String> = Rc::downgrade(&strong);

println!("{:?}", weak.upgrade()); // Some("data")
drop(strong);
println!("{:?}", weak.upgrade()); // None
```

Since the value may be gone, `Weak` doesn't give direct access. `upgrade` tries to become an `Rc` and returns an `Option`. As long as that `Rc` exists, the value stays alive.

## Choosing the direction

Ask who should keep whom alive. In a tree, the parent owns the children, so it uses `Rc`. The child only knows its parent, so it uses `Weak`:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node(name: &str) -> Rc<Node> {
    Rc::new(Node {
        name: name.to_string(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

let root = node("root");
let leaf = node("leaf");
*leaf.parent.borrow_mut() = Rc::downgrade(&root);
root.children.borrow_mut().push(Rc::clone(&leaf));

let parent = leaf.parent.borrow().upgrade();
println!("{} has {} child", parent.unwrap().name, root.children.borrow().len());

drop(root);
println!("{}", leaf.parent.borrow().upgrade().is_none()); // true
```

`Weak::new()` creates a pointer to nothing, useful until the parent is known.

## Which one to use

| You need | Use |
|---|---|
| a value on the heap, with one owner | `Box<T>` |
| several owners, only reading | `Rc<T>` |
| to change behind a `&` | `RefCell<T>`, or `Cell<T>` for small values |
| several owners that change it | `Rc<RefCell<T>>` |
| to point without keeping alive | `Weak<T>` |

For graphs with many connections, there is a simpler way out that is widely used: keep all the nodes in a `Vec` and use the indexes as pointers.

```bash
cargo run -p s12-smart-pointers --example 04_weak
```

Now, the [exercises](README.md#exercises).
