# Tests

You have been running tests since stage 1. Now for writing them.

## Unit tests

They sit in the same file as the code, in a module that only exists when testing:

```rust
pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_numbers_too() {
        assert!(is_even(-2));
        assert!(!is_even(-3));
    }
}
```

`#[cfg(test)]` leaves the module out of the final program. As a child module, it can see the private functions of its parent, so you can test the inside.

## Integration tests

Each file in `tests/` is a separate crate, which uses your library as anyone else would. It only sees what is `pub`. The exercises in this repository are tested this way.

To test a program, `env!("CARGO_BIN_EXE_name")` gives the path of the compiled binary, as in the tests of the [task manager](../../projects/02-task-manager/tests/cli.rs).

A test only fails when it panics. A function that returns `Result` can be a test too, and fails with `Err`, which allows using `?`.

## Choosing the assertion

| Macro | When it fails, shows |
|---|---|
| `assert!(condition)` | only the condition |
| `assert_eq!(a, b)` | both values |
| `assert!(matches!(x, Some(n) if n > 0))` | only the condition |

All of them accept a message at the end: `assert_eq!(a, b, "line {i}")`. It is worth adding one inside loops, where the values alone don't say which case failed.

To check that something panics:

```rust
#[test]
#[should_panic(expected = "division by zero")]
fn refuses_zero() {
    divide(1, 0);
}
```

Always include `expected`. Without it, a panic for any other reason makes the test pass.

## Running

```bash
cargo test                      # everything
cargo test negative             # only those with "negative" in the name
cargo test -- --nocapture       # shows the output of println!
cargo test -- --ignored         # those marked with #[ignore]
```

The tests run in parallel, in several threads. If two of them use the same file or the same port, they interfere with each other. Give each one its own, as the projects do with temporary files.

## Making code easy to test

Separate the calculation from the input and output. The `search` of the [mini grep](../../projects/03-mini-grep/README.md) receives a `&str` and doesn't know that files exist, so its tests are one line long. When a function needs to write, receive `impl std::io::Write` and pass a `Vec<u8>` in the test.

Next: [Documentation](02-documentation.md)
