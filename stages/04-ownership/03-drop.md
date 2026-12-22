# Drop

The compiler inserts the cleanup at the point where the owner goes out of scope. You can watch it happen with a type that announces when it is dropped:

```rust
struct Notice(&'static str);

impl Drop for Notice {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}
```

`Drop` is a trait, a set of methods a type can implement (stage 9). Its `drop` method runs right before the value disappears. `&'static str` is a fixed piece of text stored in the program itself.

## The order

```rust
{
    let a = Notice("a");
    let b = Notice("b");
    let c = Notice("c");
}
```

```text
dropping c
dropping b
dropping a
```

![Variables are dropped from the last one declared to the first](diagrams/end-of-scope.excalidraw.svg)

The reverse order protects values that depend on something created earlier: if `c` used `a`, `a` would still exist while `c` is being dropped.

## Other moments

**After a move**, only the new owner cleans up. The old variable has nothing left to give back, and that is how Rust avoids freeing twice.

**On assignment**, the old value is dropped right away:

```rust
let mut g = Notice("old g");
g = Notice("new g"); // prints "dropping old g"
```

**With `drop(value)`**, you do it early. This is handy for closing a file or releasing a lock before the scope ends:

```rust
let d = Notice("d");
drop(d); // prints "dropping d"
```

There is nothing special about this function. Its body is empty: it receives the value by move, and the value is dropped when the function ends.

The trait method, on the other hand, can't be called directly. The variable would still own the value and would drop it again at the end of the scope:

```text
error[E0040]: explicit use of destructor method
  --> drop.rs:11:7
   |
11 |     a.drop();
   |       ^^^^ explicit destructor calls not allowed
```

## Beyond memory

Files, connections and locks follow the same rule. A `File` closes itself when dropped, with no `close` or `finally`.

```bash
cargo run -p s04-ownership --example 03_drop
```

Next: [Functions](04-functions.md)
