# 14. Beyond the basics

You already know the language. This stage covers what surrounds it: how to test and document your code, how to generate code with macros, and what to do when you need something the compiler can't check.

## Notes

1. [Tests](01-tests.md): the three kinds and how to write good ones
2. [Documentation](02-documentation.md): examples that never go out of date
3. [Macros](03-macros.md): code that writes code
4. [unsafe](04-unsafe.md): taking on what the compiler can't check

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/14-beyond-the-basics/README.md).

**A**

```rust
macro_rules! double {
    ($e:expr) => {
        $e * 2
    };
}

println!("{}", double!(1 + 2));
```

**B**

```rust
macro_rules! count {
    () => { 0 };
    ($first:tt $($rest:tt)*) => { 1 + count!($($rest)*) };
}

println!("{}", count!(a b (c d) e));
```

**C**

```rust
let mut n = 1;
let p = &raw mut n;
unsafe {
    *p += 1;
}
println!("{n}");
```

## Exercises

[src/lib.rs](src/lib.rs) has five exercises. In the first one, you also write the tests and the example in the documentation.

```bash
cargo test -p s14-beyond-the-basics
```

## Further reading

- [The Book: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [The Book: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [The Book: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The rustdoc book](https://doc.rust-lang.org/rustdoc/)

After this stage comes the final project: the [HTTP server](../../projects/04-http-server/README.md).
