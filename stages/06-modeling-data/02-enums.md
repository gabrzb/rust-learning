# Enums

An enum lists the possible forms of a value, called **variants**. Unlike in most languages, each variant can carry its own data:

```rust
enum Payment {
    Cash,
    Card(String),
    Transfer { bank: u16, account: u32 },
}

let payments = [
    Payment::Cash,
    Payment::Card(String::from("4242")),
    Payment::Transfer { bank: 1, account: 9876 },
];
println!("{}", payments.len());
```

All three are of type `Payment`, so they fit in the same list and in the same parameter.

![The three variants take the same space, and a tag says which one is there](diagrams/enum-variants.excalidraw.svg)

In memory, a value holds a **tag**, which says which variant is there, and space for the largest one. The compiler often finds a way to store the tag without extra bytes.

## Compared with a struct full of optional fields

Without enums, `Payment` would be a struct with a kind, a card number, a bank and an account, where half of the fields only make sense for some kinds. Nothing would stop a cash payment from having a card number. With the enum, that state doesn't exist.

A good question when modeling: **is there a combination of fields that should never happen?** If so, there is probably an enum hidden there.

## Methods

Enums accept `impl` and `derive` just like structs:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Left,
    Right,
}

impl Direction {
    fn opposite(self) -> Self {
        if self == Direction::Left { Direction::Right } else { Direction::Left }
    }
}

println!("{:?}", Direction::Left.opposite()); // Right
```

With more than two variants, a chain of `if` becomes awkward. That is a job for `match`.

```bash
cargo run -p s06-modeling-data --example 02_enums
```

Next: [match](03-match.md)
