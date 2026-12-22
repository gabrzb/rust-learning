# RefCell

The borrow checker refuses everything it can't prove correct. Some correct programs are left out, usually those in which a value needs to change behind a `&`. `RefCell<T>` does the same check, but **while the program runs**:

```rust
use std::cell::RefCell;

let list = RefCell::new(vec![1, 2]);

list.borrow_mut().push(3);
println!("{:?}", list.borrow()); // [1, 2, 3]
```

`list` isn't `mut`, and it changed all the same. This is called **interior mutability**. `borrow()` gives something that works as a `&T` and `borrow_mut()` as a `&mut T`. The `RefCell` keeps count of how many of each exist.

The rule remains the same: many readers or one writer. What changes is what happens to those who break it:

```rust
use std::cell::RefCell;

fn main() {
    let list = RefCell::new(vec![1, 2, 3]);
    let reading = list.borrow();
    list.borrow_mut().push(4);
    println!("{}", reading.len());
}
```

```text
thread 'main' panicked at refcell_panic.rs:6:10:
RefCell already borrowed
```

It compiles, and panics when it runs. To avoid this, hold each borrow for as short a time as possible: use it in a single line, as in `list.borrow_mut().push(4)`, or limit it with a block. If a conflict is expected, `try_borrow_mut` returns a `Result`.

## Where it is useful

When a method takes `&self` but needs to write down something that doesn't matter to the outside, such as a cache or a log:

```rust
use std::cell::RefCell;
use std::collections::HashMap;

struct Squares {
    cache: RefCell<HashMap<u64, u64>>,
}

impl Squares {
    fn get(&self, n: u64) -> u64 {
        *self.cache.borrow_mut().entry(n).or_insert_with(|| n * n)
    }
}

let squares = Squares { cache: RefCell::new(HashMap::new()) };
println!("{} {}", squares.get(12), squares.get(12)); // 144 144
```

For small `Copy` values there is `Cell`, which has `get` and `set` and never panics, because it doesn't lend anything: it only swaps the whole value.

## Rc and RefCell together

`Rc` gives several owners, and `RefCell` lets them change the value:

```rust
use std::cell::RefCell;
use std::rc::Rc;

let account = Rc::new(RefCell::new(100));
let ana = Rc::clone(&account);
let bia = Rc::clone(&account);

*ana.borrow_mut() -= 30;
*bia.borrow_mut() += 5;
println!("{}", account.borrow()); // 75
```

The type is read from the outside in: several owners (`Rc`) of something that can change (`RefCell`).

It is tempting to use `Rc<RefCell<T>>` everywhere to write as in other languages. The price is trading compile errors for panics and losing track of who changes what. Try first with a single owner and `&mut`.

```bash
cargo run -p s12-smart-pointers --example 03_refcell
```

Next: [Weak](04-weak.md)
