# 2. Basics

Most of the syntax will look familiar. This stage goes quickly over what matches other languages and slows down where Rust is different: variables that don't change by default, conversions you have to write out, and blocks that produce values.

## Notes

1. [Variables](01-variables.md): `let`, `mut`, shadowing and constants
2. [Types](02-types.md): numbers, overflow, conversions, tuples and arrays
3. [Functions and expressions](03-functions-and-expressions.md): what the semicolon changes
4. [Control flow](04-control-flow.md): `if`, `loop`, `while` and `for`

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/02-basics/README.md).

**A**

```rust
let x = 5;
let x = x * 2;
{
    let x = "inner";
    println!("{x}");
}
println!("{x}");
```

**B**

```rust
let n = 7;
let size = if n > 5 { "big" } else { 0 };
println!("{size}");
```

**C**

```rust
let a = 300_i32 as u8;
let b = -1.9_f64 as i32;
println!("{a} {b}");
```

## Exercises

There are six functions in [src/lib.rs](src/lib.rs).

```bash
cargo test -p s02-basics
```

## Further reading

- [The Book: Common Programming Concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- [Rust by Example: Flow of Control](https://doc.rust-lang.org/rust-by-example/flow_control.html)
