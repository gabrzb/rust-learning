# Control flow

## if

The condition has no parentheses and must be a `bool`. Numbers and text don't count as true or false:

```rust
fn main() {
    let items = 3;
    if items {
        println!("not empty");
    }
}
```

```text
error[E0308]: mismatched types
 --> condition.rs:3:8
  |
3 |     if items {
  |        ^^^^^ expected `bool`, found integer
```

Write what you mean: `if items > 0`.

Since `if` is an expression, it replaces the ternary operator, which Rust doesn't have:

```rust
let hour = 14;
let period = if hour < 12 { "morning" } else { "afternoon" };
println!("{period}");
```

Both sides must have the same type, because `period` can only have one.

## for

It is the loop you will use most. It goes through ranges and collections:

```rust
for i in 0..3 {
    print!("{i} "); // 0 1 2
}
for i in (1..=3).rev() {
    print!("{i} "); // 3 2 1
}
for name in ["Ana", "Bia"] {
    print!("{name} ");
}
```

`0..3` leaves the end out and `0..=3` includes it. If you don't need the counter, write `for _ in 0..3`.

## while and loop

`while` repeats as long as the condition holds. `loop` repeats until a `break`, and that `break` can carry a value:

```rust
let mut n = 1;
let first_above_100 = loop {
    n *= 2;
    if n > 100 {
        break n;
    }
};
println!("{first_above_100}"); // 128
```

Prefer `loop` to `while true`. The compiler knows a `loop` only ends at a `break`, and uses that to check your variables and return values.

## Nested loops

`break` and `continue` act on the innermost loop. To reach an outer one, give it a label:

```rust
'rows: for row in 1..=3 {
    for column in 1..=3 {
        if row * column == 4 {
            println!("found at {row}, {column}"); // found at 2, 2
            break 'rows;
        }
    }
}
```

`match`, which replaces `switch`, comes in stage 6 together with enums.

```bash
cargo run -p s02-basics --example 04_control_flow
```

Now, the [exercises](README.md#exercises).
