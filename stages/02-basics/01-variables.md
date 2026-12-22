# Variables

`let` creates a variable, and its value doesn't change unless you ask for that:

```rust
fn main() {
    let count = 1;
    count = 2;
    println!("{count}");
}
```

```text
error[E0384]: cannot assign twice to immutable variable `count`
 --> immutable.rs:3:5
  |
2 |     let count = 1;
  |         ----- first assignment to `count`
3 |     count = 2;
  |     ^^^^^^^^^ cannot assign twice to immutable variable
```

With `let mut count = 1;` it compiles. When reading someone else's code, a missing `mut` is information: that value stays the same until the end of the scope.

## Shadowing

You can declare another variable with the same name. The new one hides the old one:

```rust
let input = " 42 ";
let input = input.trim();
let input: u32 = input.parse().unwrap();
println!("{}", input + 1); // 43
```

These are three variables, which is why the type can change. With `mut` there would be a single one, and it would have to stay text. Shadowing suits values that go through steps, when the previous version no longer matters.

`parse` can fail, and `unwrap` stops the program if it does. Stage 8 shows how to handle that properly.

A variable declared inside a block disappears with it, and the outer one is visible again.

## Constants

```rust
const MAX_RETRIES: u32 = 3;
const TIMEOUT_MS: u64 = 30 * 1000;
```

A constant needs a type and a value the compiler can compute. It can live outside functions and never accepts `mut`.

## Unused variables

The compiler warns about a variable nobody reads. If that is intentional, start its name with an underscore: `_result`.

```bash
cargo run -p s02-basics --example 01_variables
```

Next: [Types](02-types.md)
