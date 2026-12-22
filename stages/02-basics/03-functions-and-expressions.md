# Functions and expressions

```rust
fn area(width: f64, height: f64) -> f64 {
    width * height
}
```

Parameter and return types are mandatory. The compiler infers types inside functions, but never in their signatures, so you can use a function without reading its body.

There is no `return` above because the body ends in an expression, and its value is what the function returns.

## Statement or expression

An **expression** produces a value: `2 + 2`, `area(2.0, 3.0)`, `if`, and even a block between braces. A **statement** does something and produces no value, like a `let`. A semicolon turns an expression into a statement and discards its value.

![Inside a block, the last line without a semicolon is its value](diagrams/statement-and-expression.excalidraw.svg)

One semicolon too many is a classic beginner's error:

```rust
fn double(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", double(21));
}
```

```text
error[E0308]: mismatched types
 --> semicolon.rs:1:22
  |
1 | fn double(n: i32) -> i32 {
  |    ------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     n * 2;
  |          - help: remove this semicolon to return this value
```

`()` is the unit from the previous note: with the value discarded, there is nothing left to return.

## Where `return` fits

Use it to leave early:

```rust
fn shipping(total: u32) -> u32 {
    if total >= 100 {
        return 0;
    }

    15
}
```

On the last line, the usual style is the expression alone. Clippy points out an unnecessary `return`.

```bash
cargo run -p s02-basics --example 03_expressions
```

Next: [Control flow](04-control-flow.md)
