# Panic

A panic stops the current thread. In a simple program, that means the end of it:

```rust
let list = vec![1, 2, 3];
let position = list.len();
println!("{}", list[position]);
```

```text
thread 'main' panicked at src/main.rs:4:20:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Running with `RUST_BACKTRACE=1` shows the chain of calls up to the failure. Before closing, the program drops its values as in a normal scope end, so files are closed and memory is freed.

## Where they come from

- an index out of bounds, division by zero between integers, overflow in the dev profile;
- `panic!("message")`, when you decide to stop;
- `todo!()` and `unreachable!()`, for what isn't ready and what should never happen;
- `assert!` and `assert_eq!`, when a condition is false;
- `unwrap` and `expect`, when there is no value.

## unwrap and expect

Both take the value out of an `Option` or a `Result`, and panic if it isn't there. `expect` adds a message to the panic:

```rust
let port: u16 = "8080".parse().expect("the default port is a valid number");
println!("{port}");
```

Use the message to say why you believe it can't fail. If it does, that sentence is what tells you which belief was wrong.

## When to panic

It makes sense when continuing would only make things worse, because an assumption of the code itself was broken. It also makes sense in tests, examples and experiments.

It doesn't make sense for what comes from outside: files, network, what the user typed. All of that will fail one day with no bug in the program. That is a job for `Result`.

Next: [Result](02-result.md)
