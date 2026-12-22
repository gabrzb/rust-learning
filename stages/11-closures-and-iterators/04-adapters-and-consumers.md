# Adapters and consumers

An **adapter** receives an iterator and returns another. A **consumer** ends the chain and produces a value.

## Adapters

| Method | What it does |
|---|---|
| `map(f)` | transforms each item |
| `filter(f)` | keeps those for which `f` is true |
| `filter_map(f)` | transforms and keeps only the `Some` |
| `enumerate()` | adds the position: `(0, a)`, `(1, b)` |
| `zip(other)` | pairs with another iterator, up to the end of the shorter one |
| `take(n)`, `skip(n)` | the first `n`, or all but them |
| `chain(other)` | one after the other |
| `flat_map(f)` | each item becomes several, all in one sequence |
| `rev()` | from the end to the beginning |
| `copied()`, `cloned()` | from `&T` to `T` |

## Consumers

| Method | Returns |
|---|---|
| `collect()` | a collection |
| `sum()`, `count()`, `min()`, `max()` | a number, or an `Option` in the last two |
| `find(f)`, `position(f)` | the first one that fits, or its index |
| `any(f)`, `all(f)` | `bool`, stopping as soon as it is decided |
| `fold(start, f)` | anything, accumulating item by item |

```rust
let names = ["Ana", "Bia", "Caio"];
let ages = [30, 17, 45];

let adults: Vec<&str> = names
    .iter()
    .zip(ages)
    .filter(|(_, age)| *age >= 18)
    .map(|(name, _)| *name)
    .collect();
println!("{adults:?}"); // ["Ana", "Caio"]

println!("{}", ages.iter().sum::<i32>());                        // 92
println!("{:?}", names.iter().max_by_key(|name| name.len()));    // Some("Caio")
println!("{}", ages.iter().fold(String::new(), |text, n| format!("{text}<{n}>"))); // <30><17><45>
```

## Why there are so many `*` and `&`

`iter()` gives `&T`, and `filter` only lends the item to the closure, so it receives a `&&T`. There are three ways to deal with it, all equivalent:

```rust
let numbers = [1, 2, 3, 4];
let a: Vec<&i32> = numbers.iter().filter(|n| **n > 2).collect();
let b: Vec<&i32> = numbers.iter().filter(|&&n| n > 2).collect();
let c: Vec<i32> = numbers.iter().copied().filter(|n| *n > 2).collect();
println!("{a:?} {b:?} {c:?}");
```

For numbers, `copied()` at the start tends to be the most readable.

## collect makes many things

```rust
fn main() {
    let doubled = [1, 2, 3].iter().map(|n| n * 2).collect();
    println!("{doubled:?}");
}
```

```text
error[E0283]: type annotations needed
 --> collect.rs:2:9
  |
2 |     let doubled = [1, 2, 3].iter().map(|n| n * 2).collect();
  |         ^^^^^^^                                   ------- type must be known at this point
```

`collect` produces whatever you ask for, so you have to ask. `Vec<_>` is enough, since the item type is known. Some of the options:

```rust
use std::collections::HashMap;

let word: String = ['r', 'u', 's', 't'].iter().rev().collect();
let lengths: HashMap<&str, usize> = ["a", "bb"].into_iter().map(|w| (w, w.len())).collect();
println!("{word} {}", lengths["bb"]); // tsur 2

let good: Result<Vec<i32>, _> = ["1", "2"].iter().map(|t| t.parse::<i32>()).collect();
let bad: Result<Vec<i32>, _> = ["1", "x"].iter().map(|t| t.parse::<i32>()).collect();
println!("{good:?} {}", bad.is_err()); // Ok([1, 2]) true
```

The last one is worth keeping in mind: from many `Result`s, a single one comes out, with all the values or with the first error.

## When to prefer a `for`

If the chain needs several mutable variables, a `break` in the middle or long closures, the loop is clearer. It is also the right choice when the goal is an effect, such as printing, and not a new value.

```bash
cargo run -p s11-closures-and-iterators --example 04_adapters
```

Now, the [exercises](README.md#exercises).
