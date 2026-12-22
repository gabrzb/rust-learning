# Shared references

`&value` creates a reference, and `&Type` is the type of a parameter that receives one:

```rust
fn length(text: &String) -> usize {
    text.len()
}

fn main() {
    let greeting = String::from("hello");
    let n = length(&greeting);

    println!("{greeting} has {n} bytes"); // hello has 5 bytes
}
```

The `&` shows up on both sides. Whoever reads the call sees that `greeting` is only being lent, and whoever reads the signature sees that `length` keeps nothing. When the function ends, the reference goes away and the `String` stays with its owner.

Inside, a reference is an address, like a pointer in C. The difference is that it is never null and always points to a valid value.

## As many as you like

A shared reference only reads, so any number of them can exist at once. They are `Copy`: passing one along doesn't invalidate the original.

```rust
let text = String::from("rust");
let a = &text;
let b = a;
println!("{text} {a} {b}");
```

## Reaching the value

The `*` operator follows the reference to the value:

```rust
let n = 5;
let r = &n;
println!("{}", *r + 1); // 6
```

You will rarely write it for reading. The dot follows references on its own, so `text.len()` works the same with a `String` and a `&String`, and `println!` does it too.

## Borrowing in a loop

This is the fix for the `for` that consumed the `Vec` in stage 4:

```rust
let names = vec![String::from("Ana"), String::from("Bia")];

for name in &names {
    println!("{name}");
}

println!("{}", names.len()); // 2
```

Each `name` is a `&String`, and the `Vec` remains yours.

```bash
cargo run -p s05-borrowing --example 01_shared
```

Next: [Mutable references](02-mutable-references.md)
