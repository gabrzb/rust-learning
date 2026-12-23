# 12. Smart pointers

A reference only borrows. A **smart pointer** is a struct that points to a value and also takes care of it: it owns the value and decides when to free it. `String` and `Vec` already fit this description.

This stage covers the ones that solve what the ownership rules seem to forbid: types that contain themselves, values with several owners, and changes through a shared reference. None of them turns the rules off. Each one moves a check to another place, at a known cost.

## Notes

1. [Box](01-box.md): a value on the heap
2. [Rc](02-rc.md): several owners
3. [RefCell](03-refcell.md): checking the borrows while running
4. [Weak](04-weak.md): cycles and how to avoid them

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/12-smart-pointers/README.md).

**A**

```rust
use std::rc::Rc;

let a = Rc::new(String::from("x"));
let b = Rc::clone(&a);
{
    let _c = Rc::clone(&b);
    print!("{} ", Rc::strong_count(&a));
}
println!("{} {}", Rc::strong_count(&a), a == b);
```

**B**

```rust
use std::cell::RefCell;

let n = RefCell::new(1);
*n.borrow_mut() += 1;
let r = n.borrow();
println!("{} {}", r, n.try_borrow_mut().is_err());
```

**C**

```rust
let a = Box::new(5);
let b = a;
println!("{}", *a + *b);
```

## Exercises

There are five exercises in [src/lib.rs](src/lib.rs). The last one builds a tree in which children know their parent.

```bash
cargo test -p s12-smart-pointers
```

## Further reading

- [The Book: Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [std::rc](https://doc.rust-lang.org/std/rc/index.html)
- [std::cell](https://doc.rust-lang.org/std/cell/index.html)
