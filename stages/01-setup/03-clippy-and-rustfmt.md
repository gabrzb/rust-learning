# Clippy and rustfmt

`cargo fmt` rewrites the files in the community's standard style. Set your editor to run it on save and stop thinking about it.

`cargo clippy` runs the same checks as `cargo check` and adds hundreds of its own. This code compiles and works:

```rust
fn main() {
    let active = true;

    if active == true {
        println!("on");
    }
}
```

Clippy still has something to say:

```text
warning: equality checks against true are unnecessary
 --> src/main.rs:4:8
  |
4 |     if active == true {
  |        ^^^^^^^^^^^^^^ help: try: `active`
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#bool_comparison
```

The link explains the reason behind each rule. While you are learning, it is a good way to pick up idiomatic Rust: write it your way, run Clippy and compare.

For the editor, install **rust-analyzer**. It shows errors as you type, along with the types the compiler inferred.

Next: [Reading errors](04-reading-errors.md)
