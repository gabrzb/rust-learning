# 8. Errors

Rust has no exceptions. It separates two situations that other languages tend to mix:

- **A bug in the program**, such as an index out of bounds: there is no way to continue safely, and the program panics.
- **Something that can go wrong in normal use**, such as a missing file: the function returns a `Result`, and whoever called it decides what to do.

Since the possibility of failure is in the function's type, you know what can go wrong just by reading its signature.

## Notes

1. [Panic](01-panic.md): when to stop everything
2. [Result](02-result.md): returning the error as a value
3. [The ? operator](03-question-mark.md): passing the error on
4. [Your own error type](04-your-own-error.md): saying exactly what failed

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/08-errors/README.md).

**A**

```rust
let n: i32 = "12a".parse().unwrap_or(-1);
println!("{n}");
```

**B**

```rust
fn add(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    println!("start");
    let sum = a.parse::<i32>()? + b.parse::<i32>()?;
    println!("end");
    Ok(sum)
}

println!("{}", add("1", "x").is_err());
```

**C**

```rust
fn half(n: i32) -> Option<i32> {
    if n % 2 == 0 { Some(n / 2) } else { None }
}

fn quarter(n: i32) -> Result<i32, String> {
    let h = half(n)?;
    Ok(h / 2)
}

println!("{:?}", quarter(8));
```

## Exercises

[src/lib.rs](src/lib.rs) has five exercises. In the last two you also write the conversions that `?` needs.

```bash
cargo test -p s08-errors
```

## Further reading

- [The Book: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust by Example: Error handling](https://doc.rust-lang.org/rust-by-example/error.html)
- [std::result](https://doc.rust-lang.org/std/result/index.html)

After this stage, build the second project: the [task manager](../../projects/02-task-manager/README.md).
