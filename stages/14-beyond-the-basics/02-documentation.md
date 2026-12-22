# Documentation

Comments with `///` document the item right below. They accept Markdown, and `cargo doc --open` turns them into the same kind of page as the standard library:

````rust
/// Returns the percentage that `part` is of `total`.
///
/// # Examples
///
/// ```
/// use my_crate::percentage;
///
/// assert_eq!(percentage(1, 4), Some(25.0));
/// assert_eq!(percentage(1, 0), None);
/// ```
pub fn percentage(part: u32, total: u32) -> Option<f64> {
    if total == 0 {
        return None;
    }
    Some(f64::from(part) * 100.0 / f64::from(total))
}
````

The first line appears in lists and search results, so it should say everything in one sentence. The usual sections are `# Examples`, `# Errors`, for those that return `Result`, `# Panics` and `# Safety`.

`//!` documents what it is inside of. At the top of `lib.rs`, it introduces the whole crate.

## The examples are tests

`cargo test` compiles and runs each block of code in the documentation. If you change the function and forget the example, the test fails. This is called a **doctest**.

Each block works as a separate program, so it needs the `use`. Lines started with `#` run but don't show up on the page, which is handy for setup. There are also marks for special cases:

| After the three backticks | Effect |
|---|---|
| nothing | compiles and runs |
| `no_run` | only compiles |
| `should_panic` | must panic |
| `compile_fail` | must not compile |
| `text` | isn't code |

## Links

A name between brackets becomes a link: ``[`Option`]`` or ``[`percentage`]``. `cargo doc` warns when it points to nothing.

## What to write

The signature already gives the types. Write what it doesn't say: what happens in extreme cases, when it returns an error, what unit a number is in. Repeating the name of the function in other words helps nobody.

Next: [Macros](03-macros.md)
