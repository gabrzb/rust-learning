# Traits of the standard library

Much of Rust's syntax calls traits underneath. By implementing them, your types work with operators, `for`, `println!` and `?` just like the native ones.

| You write | Trait |
|---|---|
| `{}` and `{:?}` | `Display` and `Debug` |
| `a == b` | `PartialEq` |
| `a < b`, `sort()` | `PartialOrd`, `Ord` |
| `a + b`, `a - b`, `-a` | `Add`, `Sub`, `Neg` |
| `list[i]` | `Index` |
| `for x in y` | `IntoIterator` (stage 11) |
| `f(x)` | `Fn`, `FnMut`, `FnOnce` (stage 11) |
| `*x` | `Deref` (stage 12) |

## Deriving or writing

`derive` covers the obvious case: comparing, copying or showing field by field. Write it by hand when the rule is different.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

let mut versions = [
    Version { major: 1, minor: 9 },
    Version { major: 0, minor: 12 },
    Version { major: 1, minor: 2 },
];
versions.sort();
println!("{:?}", versions[0]); // Version { major: 0, minor: 12 }
```

The derived order compares the fields in the order they were declared. If `minor` came first, the result would be another.

`Partial` in the names exists because of floating point: `NaN` isn't equal to anything, nor greater or smaller. `Eq` and `Ord` promise that this never happens, which is why `f64` doesn't implement them and `sort()` rejects a `Vec<f64>`. For that case there is `sort_by(f64::total_cmp)`.

## Operators

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

println!("{:?}", Point { x: 1, y: 2 } + Point { x: 10, y: 20 });
```

`type Output` is an **associated type**: a type that each implementation fills in. Here it says what the sum results in.

## One implementation gives another

Some traits come for free with others:

- with `Display`, you get `to_string()`;
- with `From<A> for B`, you get `into()` from `A` to `B`.

```rust
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

let hot: Fahrenheit = Celsius(40.0).into();
println!("{}", hot.0); // 104
```

It works because the standard library has an implementation for **every** type that satisfies a bound, something like `impl<T: Display> ToString for T`. This is called a **blanket implementation**, and you can write them for your own traits.

So always implement `From`, never `Into`, and `Display`, never `ToString`.

```bash
cargo run -p s09-generics-and-traits --example 03_standard_traits
```

Next: [impl and dyn](04-impl-and-dyn.md)
