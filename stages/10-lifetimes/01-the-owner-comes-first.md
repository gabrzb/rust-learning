# The owner comes first

A reference can't outlive the value it points to. In stage 5 you saw the error that this causes. Now look at how the compiler finds out:

![The reference is valid while its use fits inside the life of the owner](diagrams/owner-and-reference.excalidraw.svg)

It compares two stretches of code:

- the life of the **owner**, from its creation to the drop;
- the life of the **reference**, from its creation to its last use.

If the second one fits inside the first one, all is well. On the right side of the drawing, `r` is used after `text` is gone, and the program doesn't compile.

It all happens at compile time. No lifetime exists while the program runs, so nothing is checked there and nothing gets slower.

## The function that doesn't work

It is common to try to return a reference to something created inside the function:

```rust
fn greeting() -> &'static str {
    let text = String::from("hello");
    &text
}
```

```text
error[E0515]: cannot return reference to local variable `text`
 --> local_ref.rs:3:5
  |
3 |     &text
  |     ^^^^^ returns a reference to data owned by the current function
```

No annotation fixes this, because `text` really is dropped when the function returns. The result must be an owned value:

```rust
fn greeting() -> String {
    String::from("hello")
}

println!("{}", greeting());
```

A useful rule: **a function can only return a reference to something it received**, or to something that lives for the whole program.

Next: [Annotations in functions](02-annotations-in-functions.md)
