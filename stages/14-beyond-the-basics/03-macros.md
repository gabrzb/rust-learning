# Macros

`println!`, `vec!` and `assert_eq!` do things that functions can't: they accept any number of arguments and receive code, not values. The `!` marks the call of a **macro**, which is replaced with other code before the types are checked.

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

println!("{}", square!(7)); // 49
```

It works like a `match` over the syntax. On the left is the pattern, and on the right, the code that takes its place. `$x:expr` captures an expression and calls it `$x`.

The most used kinds are `expr` (expression), `ident` (name), `ty` (type), `literal` and `tt`, which accepts any piece.

## Repeating

`$( ... ),*` captures zero or more times, separated by commas. On the right side, the same form repeats the code once for each capture:

```rust
macro_rules! list {
    ($($item:expr),* $(,)?) => {{
        let mut items = Vec::new();
        $(items.push($item);)*
        items
    }};
}

println!("{:?}", list![1, 2, 3]); // [1, 2, 3]
```

`$(,)?` accepts a comma at the end. The double braces are the macro's own and those of a block, which lets it have variables and produce a value.

`*` means zero or more, `+` one or more, and `?` zero or one.

## Precautions

**An expression is repeated as it was written.** In `square!(next())`, `next()` is called twice. Store it in a variable first:

```rust
macro_rules! square {
    ($x:expr) => {{
        let value = $x;
        value * value
    }};
}

let mut calls = 0;
let mut next = || { calls += 1; calls + 2 };
println!("{}", square!(next())); // 9
println!("{calls}");             // 1
```

**Variables don't get mixed up.** If whoever calls the macro also has a `value`, it is another one. This is called **hygiene**.

**The definition comes first.** A `macro_rules!` only exists after the point where it was written. To export it from the crate, use `#[macro_export]`, and call the items of the crate itself with `$crate::`.

To see the result, install `cargo-expand` and run `cargo expand`.

## When to write one

Try a function or a generic first. They give clearer errors and are easier to read. A macro is worth it when the number of arguments varies, when you need new syntax, or to avoid many almost identical `impl`s:

```rust
trait Describe {
    fn describe() -> String;
}

macro_rules! describe {
    ($($t:ty),*) => {
        $(impl Describe for $t {
            fn describe() -> String {
                format!("{} takes {} bytes", stringify!($t), size_of::<$t>())
            }
        })*
    };
}

describe!(u8, u32, f64);
println!("{}", <u32 as Describe>::describe()); // u32 takes 4 bytes
```

There is another family, the **procedural macros**, which are Rust programs that receive and return code. That is what `#[derive(...)]` and `#[tokio::main]` are. They need their own crate and are left out of this path.

```bash
cargo run -p s14-beyond-the-basics --example 03_macros
```

Next: [unsafe](04-unsafe.md)
