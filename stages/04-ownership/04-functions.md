# Functions

Passing an argument works like an assignment: the parameter receives the value by move, or by copy if the type is `Copy`.

```rust
fn length(text: String) -> usize {
    text.len()
}

fn main() {
    let greeting = String::from("hello");
    let n = length(greeting);

    println!("{greeting} has {n} bytes");
}
```

```text
error[E0382]: borrow of moved value: `greeting`
 --> function.rs:9:16
  |
6 |     let greeting = String::from("hello");
  |         -------- move occurs because `greeting` has type `String`, which does not implement the `Copy` trait
7 |     let n = length(greeting);
  |                    -------- value moved here
8 |
9 |     println!("{greeting} has {n} bytes");
  |                ^^^^^^^^ value borrowed here after move
```

`text` became the owner and was dropped at the end of `length`. By the time `main` tries to print the greeting, it is gone.

## Returning hands ownership back

```rust
fn with_exclamation(mut text: String) -> String {
    text.push('!');
    text
}

let greeting = with_exclamation(String::from("hello"));
```

Returning is a move as well: the same `String` goes in, gets changed and comes out. The `mut` belongs to the parameter. The owner decides whether the value can change, even if the original variable wasn't `mut`.

## What the signature says

A `String` parameter announces that the function will keep the text. That suits functions that store or transform the value.

It doesn't suit `length`, which only needs to look. You could return the text along with the result:

```rust
fn length(text: String) -> (String, usize) {
    let n = text.len();
    (text, n)
}
```

It works, but the caller has to take back something they never wanted to give away. Stage 5 fixes this with borrowing: the function uses the value and the owner stays the same.

```bash
cargo run -p s04-ownership --example 04_functions
```

Now, the [exercises](README.md#exercises).
