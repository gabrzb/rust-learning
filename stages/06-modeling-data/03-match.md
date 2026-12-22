# match

`match` compares a value with several patterns, from top to bottom, and runs the first one that fits. The pattern also takes the data out of the variant:

```rust
enum Payment {
    Cash,
    Card(String),
    Transfer { bank: u16, account: u32 },
}

fn describe(payment: &Payment) -> String {
    match payment {
        Payment::Cash => String::from("cash"),
        Payment::Card(number) => format!("card {number}"),
        Payment::Transfer { bank, .. } => format!("transfer to bank {bank}"),
    }
}

println!("{}", describe(&Payment::Card(String::from("4242")))); // card 4242
```

It is an expression, so every arm must produce the same type. `..` ignores the fields that don't matter.

Since `payment` is a reference, `number` and `bank` are references as well. Nothing is moved out of the enum.

## No case left out

With the same `Payment`, this function forgets one of the variants:

```rust
fn fee(payment: &Payment) -> u32 {
    match payment {
        Payment::Cash => 0,
        Payment::Card(_) => 3,
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `&Payment::Transfer { .. }` not covered
  --> missing_arm.rs:8:11
   |
 8 |     match payment {
   |           ^^^^^^^ pattern `&Payment::Transfer { .. }` not covered
```

This is more useful than it looks. When you add a variant to an enum, the compiler shows every `match` that needs to deal with it.

The `_` pattern accepts whatever is left. Avoid it with your own enums, because it silences exactly that warning.

## Patterns for ordinary values

```rust
fn classify(temperature: i32) -> &'static str {
    match temperature {
        i32::MIN..=0 => "freezing",
        1..=15 => "cold",
        t if t % 2 == 0 => "mild and even",
        20 | 25 | 30 => "a round number",
        _ => "warm",
    }
}

println!("{} {} {}", classify(-3), classify(18), classify(25));
```

- `1..=15` accepts a range;
- `|` separates alternatives;
- a name such as `t` accepts anything and stores the value;
- the `if` after the pattern, called a **guard**, adds a condition.

You can match several things at once with a tuple: `match (a, b) { (0, _) => ..., ... }`.

```bash
cargo run -p s06-modeling-data --example 03_match
```

Next: [Option](04-option.md)
