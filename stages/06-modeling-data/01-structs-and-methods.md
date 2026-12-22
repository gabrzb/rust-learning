# Structs and methods

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

let width = 30;
let door = Rectangle { width, height: 50 };
println!("{}", door.height);
```

All fields must be filled in. When a variable has the same name as the field, writing it once is enough.

`mut` applies to the whole variable: there is no way to make a single field mutable.

## Methods

Functions about a type go in an `impl` block:

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(side: u32) -> Self {
        Self { width: side, height: side }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn widen(&mut self, extra: u32) {
        self.width += extra;
    }

    fn into_sides(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

let mut tile = Rectangle::square(3);
tile.widen(2);
println!("{}", tile.area()); // 15
println!("{:?}", tile.into_sides()); // (5, 3)
```

The first parameter tells what the method does with the value. It is the same choice as in any function:

| Receives | Meaning |
|---|---|
| `&self` | only reads |
| `&mut self` | changes the value |
| `self` | takes the value, which can't be used afterwards |

Without `self`, it is an **associated function**, called with `::`. It usually creates values. Rust has no constructors: `new` is only a naming custom. `Self` is short for the type of the `impl`.

When you call `tile.area()`, the compiler adds the `&` or `&mut` by itself.

## Ready-made behavior

`derive` generates common implementations:

```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Rectangle {
    width: u32,
    height: u32,
}

let a = Rectangle::default();
println!("{a:?} {}", a == a.clone()); // Rectangle { width: 0, height: 0 } true
```

- `Debug` prints with `{:?}`, and `{:#?}` puts one field per line;
- `PartialEq` allows `==`, comparing field by field;
- `Default` fills in each field with its default value.

Without `derive`, a struct can't be printed, compared or cloned.

## Copying the remaining fields

`..other` completes the fields you didn't mention:

```rust
#[derive(Debug, Default)]
struct Config { port: u16, verbose: bool, retries: u8 }

let config = Config { port: 8080, ..Config::default() };
println!("{config:?}");
```

The remaining fields come by move or copy, according to their type.

## Tuple structs

A struct can have unnamed fields. With a single one, it gives a meaning to an ordinary type:

```rust
struct Meters(f64);
struct Seconds(f64);

fn speed(distance: Meters, time: Seconds) -> f64 {
    distance.0 / time.0
}

println!("{}", speed(Meters(100.0), Seconds(9.58)));
```

Swapping the arguments is now a compile error. This pattern is called a **newtype**, and it costs nothing while the program runs.

```bash
cargo run -p s06-modeling-data --example 01_structs
```

Next: [Enums](02-enums.md)
