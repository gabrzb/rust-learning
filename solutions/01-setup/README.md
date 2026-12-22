# Solutions: setup

The code exercises are solved in [lib.rs](lib.rs).

## Practice

```rust
fn main() {
    let year: u32 = 2015;
    let stable = true;
    if stable {
        println!("Rust 1.0 came out in {year}");
    }
}
```

- `"2015"` is text, and the variable asks for a `u32` (E0308).
- `yaer` doesn't exist (E0425). The compiler suggests the closest name.
- Clippy asks you to replace `stable == true` with `stable`.
- `cargo fmt` indents the first line.
