# The ? operator

Often, the function where the error shows up isn't the one that should handle it. Passing it on by hand gets repetitive:

```rust
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a = match a.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    let b = match b.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    Ok(a + b)
}
```

`?` does exactly that:

```rust
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    Ok(a.parse::<i32>()? + b.parse::<i32>()?)
}

println!("{:?}", add("2", "3")); // Ok(5)
```

With `Ok`, the expression gets the value. With `Err`, the function returns right there.

![The error goes up through each ? until a function decides to handle it](diagrams/error-path.excalidraw.svg)

Unlike an exception, each point where the function may exit is marked in the code.

It also works with `Option`: a `None` makes the function return `None`. What you can't do is mix them. In a function that returns `Result`, turn the `Option` into one first with `ok_or`.

## In main

```rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> question_main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

`?` needs somewhere to return the error to. `main` can return a `Result`:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "42".parse()?;
    println!("{n}");
    Ok(())
}
```

If the result is `Err`, the program prints the error and exits with code 1.

`Box<dyn Error>` means "any error". It is handy when a function can fail in several ways and nobody will tell them apart, which is the case of `main` and small scripts. Stage 9 explains `dyn` and stage 12 explains `Box`.

```bash
cargo run -p s08-errors --example 03_question_mark
```

Next: [Your own error type](04-your-own-error.md)
