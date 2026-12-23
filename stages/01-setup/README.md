# 1. Setup

By the end of this stage you can create, run and check a Rust project, and read what the compiler tells you. That last skill pays off in every other stage, because Rust reports at compile time many mistakes that other languages only reveal while running.

## Notes

1. [Toolchain](01-toolchain.md): installing Rust and what each program does
2. [Cargo](02-cargo.md): creating, building and running a project
3. [Clippy and rustfmt](03-clippy-and-rustfmt.md): style and common mistakes
4. [Reading errors](04-reading-errors.md): the anatomy of a compiler message

## Practice

Create a project **outside this repository**. Inside it, Cargo would try to add the new project to the workspace.

1. Run `cargo new playground` and then `cargo run`.
2. Paste the program below into `src/main.rs`. It has two errors. Fix them using only the compiler messages.
3. Run `cargo clippy` and follow its suggestion.
4. Run `cargo fmt` and see what changed.

```rust
fn main() {
let year: u32 = "2015";
    let stable = true;
    if stable == true {
        println!("Rust 1.0 came out in {yaer}");
    }
}
```

The answer is in the [solutions](../../solutions/01-setup/README.md).

## Exercises

The two functions in [src/lib.rs](src/lib.rs) are simple on purpose. They show how the exercises work in the other stages: `todo!()` compiles, but panics when it runs, so every test starts out failing.

```bash
cargo test -p s01-setup
```

## Further reading

- [The Book: Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Error codes index](https://doc.rust-lang.org/error_codes/error-index.html)
