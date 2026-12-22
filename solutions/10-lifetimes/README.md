# Solutions: lifetimes

The code exercises are solved in [lib.rs](lib.rs).

## Fix the signatures

**A.** The result may come from either one, so both are related to it:

```rust
fn first_or<'a>(items: &'a [String], default: &'a String) -> &'a String {
    items.first().unwrap_or(default)
}
```

**B.** The result is always a part of `text`. By taking `'a` off `prefix`, the program compiles and prints `hello`:

```rust
fn trim_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}
```

**C.** The struct needs a parameter:

```rust
struct Quote<'a> {
    text: &'a str,
    author: &'a str,
}
```

With `Quote<'a, 'b>`, each field could come from a text with a different duration. It is rarely needed.
