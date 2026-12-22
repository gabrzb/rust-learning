# Structs and 'static

## Structs that borrow

So far, your structs were owners of their data. If a field is a reference, the struct has to say so:

```rust
struct Excerpt {
    text: &str,
}
```

```text
error[E0106]: missing lifetime specifier
 --> struct_ref.rs:2:11
  |
2 |     text: &str,
  |           ^ expected named lifetime parameter
```

```rust
#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn first_sentence(source: &'a str) -> Self {
        let end = source.find('.').unwrap_or(source.len());
        Self { text: &source[..end] }
    }

    fn text(&self) -> &'a str {
        self.text
    }
}

let book = String::from("Call me Ishmael. Some years ago...");
let sentence;
{
    let excerpt = Excerpt::first_sentence(&book);
    sentence = excerpt.text();
} // the excerpt is gone, but the text belongs to `book`
println!("{sentence}"); // Call me Ishmael
```

`Excerpt<'a>` reads as "an excerpt that borrows something for `'a`". It can't outlive the `book`.

Look at the return of `text`. With `&str`, elision would tie it to `&self`, and `sentence` would be invalid once `excerpt` was gone. With `&'a str`, it is tied to the original text.

## Should the struct borrow?

A field `String` is easier to work with: the struct goes anywhere and imposes nothing on whoever uses it. References are worth it in short-lived structs that look into a larger text, such as parsers and iterators.

When in doubt, start with owned data. An annotation that spreads through all your types is usually a sign that some of them should own what they hold.

## 'static

`'static` is the lifetime of the whole program. All literals have it, because they are stored in the executable:

```rust
let language: &'static str = "Rust";
println!("{language}");
```

The compiler sometimes suggests `'static` in an error message. Be suspicious: the real problem is almost always a reference to something that lives too little, and the fix is to return an owned value or to relate the parameters.

As a bound, `T: 'static` means something else: the type doesn't hold any borrow that could expire. A `String` satisfies it, even if it is dropped soon. You will see it with threads, in stage 13.

```bash
cargo run -p s10-lifetimes --example 04_structs
```

Now, the [exercises](README.md#exercises).
