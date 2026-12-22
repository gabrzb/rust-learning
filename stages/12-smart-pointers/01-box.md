# Box

`Box<T>` puts a value on the heap and keeps the pointer on the stack. It has a single owner, and the value is dropped along with it.

```rust
let boxed = Box::new(5);
println!("{}", *boxed + 1); // 6
```

For an integer this is pointless. A `Box` is useful in three situations:

- a type that contains itself;
- a trait object, the `Box<dyn Trait>` of [stage 9](../09-generics-and-traits/04-impl-and-dyn.md);
- a very large value that would be expensive to move around. With the `Box`, only the pointer moves.

## Types that contain themselves

```rust
enum List {
    Item(i32, List),
    End,
}
```

```text
error[E0072]: recursive type `List` has infinite size
 --> recursive.rs:1:1
  |
1 | enum List {
  | ^^^^^^^^^
2 |     Item(i32, List),
  |               ---- recursive without indirection
```

To reserve space on the stack, the compiler adds up the size of the fields. Here the sum never ends: a `List` contains a `List`, which contains another. A pointer breaks the chain, because it always has 8 bytes:

```rust
enum List {
    Item(i32, Box<List>),
    End,
}

fn length(list: &List) -> u32 {
    match list {
        List::Item(_, rest) => 1 + length(rest),
        List::End => 0,
    }
}

let list = List::Item(1, Box::new(List::Item(2, Box::new(List::End))));
println!("{} {}", length(&list), size_of::<List>()); // 2 16
```

Trees follow the same idea, usually with `Option<Box<Node>>`: there is either a child or `None`.

Linked lists are a good exercise, but rarely a good choice. A `Vec` keeps its items side by side and is faster in almost everything.

## Deref: acting like a reference

`*boxed` works because `Box` implements the `Deref` trait, which says what is on the other side of the pointer. The compiler also uses it by itself when the types don't match:

```rust
fn shout(text: &str) -> String {
    text.to_uppercase()
}

let name = Box::new(String::from("ana"));
println!("{}", shout(&name)); // ANA
println!("{}", name.len());   // 3
```

From `&Box<String>` to `&String`, and from there to `&str`. This is called **deref coercion**, and it is the reason why `&String` works where `&str` is expected.

```bash
cargo run -p s12-smart-pointers --example 01_box
```

Next: [Rc](02-rc.md)
