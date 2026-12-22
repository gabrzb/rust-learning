# Reading errors

```rust
fn main() {
    let age: u32 = "42";
    println!("{age}");
}
```

```text
error[E0308]: mismatched types
 --> mismatch.rs:2:20
  |
2 |     let age: u32 = "42";
  |              ---   ^^^^ expected `u32`, found `&str`
  |              |
  |              expected due to this
```

Read it in this order:

1. **The first line** says what went wrong and gives the error a code.
2. **The arrow `-->`** gives file, line and column.
3. **The `^^^^`** mark the exact spot of the problem.
4. **The `----`** mark what led to it. Here, the type you declared is why the compiler expected a `u32`.

Many messages end with a `help:` that suggests a fix. It usually compiles, but the compiler doesn't know your intention. Read it before accepting.

## When there are many errors

Fix the first one and compile again. One mistake often causes others further down, and they disappear with it.

## When the message isn't enough

Every code has a longer explanation, with examples:

```bash
rustc --explain E0308
```

## Error, warning and panic

An **error** stops compilation. A **warning** doesn't, but usually points at something forgotten, such as a variable nobody uses. A **panic** happens while the program runs: it stops with a message that includes the file and line. That is what `todo!()` does in the exercises.

Now, the [practice](README.md#practice).
