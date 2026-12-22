# Option

Rust has no `null`. When a value may be missing, the type says so:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

It is an ordinary enum from the standard library, and `T` is any type. `Some` and `None` can be used without the prefix.

The gain is that an `Option<i32>` isn't an `i32`. You can't forget to check:

```rust
fn main() {
    let found: Option<i32> = Some(5);
    println!("{}", found + 1);
}
```

```text
error[E0369]: cannot add `{integer}` to `Option<i32>`
 --> option_add.rs:3:26
  |
3 |     println!("{}", found + 1);
  |                    ----- ^ - {integer}
  |                    |
  |                    Option<i32>
```

## Getting to the value

**`match`**, when both cases matter:

```rust
let numbers = [10, 20, 30];

match numbers.get(5) {
    Some(n) => println!("found {n}"),
    None => println!("no such position"),
}
```

**`if let`**, when only one of them does:

```rust
let nickname = Some("Nana");

if let Some(name) = nickname {
    println!("known as {name}");
}
```

**`let else`**, to leave early if the value isn't there. The variable remains available after it, without nesting:

```rust
fn first_char_upper(text: &str) -> String {
    let Some(first) = text.chars().next() else {
        return String::new();
    };

    first.to_uppercase().to_string()
}

println!("{}", first_char_upper("rust")); // R
```

The `else` block must leave: `return`, `break`, `continue` or a panic.

The three work with any enum, not only `Option`.

## Methods that save a match

```rust
let some: Option<u32> = Some(4);
let none: Option<u32> = None;

println!("{}", none.unwrap_or(0));          // 0
println!("{:?}", some.map(|n| n * 10));     // Some(40)
println!("{:?}", none.or(Some(1)));         // Some(1)
println!("{} {}", some.is_some(), none.is_none()); // true true
```

`|n| n * 10` is a closure, a function without a name (stage 11). `map` applies it to the value if there is one and leaves `None` as it is.

`unwrap` gives the value or stops the program with a panic. It is fine in tests and quick experiments.

## Option and ownership

`if let Some(n) = name` moves the content out of `name` if it isn't `Copy`. To only look, match on a reference: `if let Some(n) = &name`. To take the value and leave `None` in its place, there is `take`:

```rust
let mut slot = Some(String::from("key"));
let taken = slot.take();
println!("{taken:?} {slot:?}"); // Some("key") None
```

```bash
cargo run -p s06-modeling-data --example 04_option
```

Now, the [exercises](README.md#exercises).
