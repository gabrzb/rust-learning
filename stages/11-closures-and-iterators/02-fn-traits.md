# Fn, FnMut and FnOnce

Each closure has its own type, created by the compiler and without a name. To receive one, you use a trait that says how it can be called:

| Trait | Can be called | Because the closure |
|---|---|---|
| `Fn` | any number of times, even at the same time | only reads what it captured |
| `FnMut` | any number of times, one at a time | changes what it captured |
| `FnOnce` | once | may give away what it captured |

The compiler decides which ones a closure implements by looking at its body. They are nested: every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`.

```rust
fn repeat(times: u32, mut action: impl FnMut(u32)) {
    for i in 0..times {
        action(i);
    }
}

let mut sum = 0;
repeat(4, |i| sum += i);
println!("{sum}"); // 6
```

The bound reads like a signature: `FnMut(u32)` receives a `u32` and returns nothing, and `Fn(&str) -> bool` receives a text and returns a `bool`.

## The one that only works once

```rust
fn main() {
    let name = String::from("Ana");
    let give = || name;
    give();
    give();
}
```

```text
error[E0382]: use of moved value: `give`
 --> once.rs:5:5
  |
4 |     give();
  |     ------ `give` moved due to this call
5 |     give();
  |     ^^^^ value used here after move
```

The first call moves `name` out. There is nothing left to give in the second one. If you didn't mean to give it away, return `name.clone()` or a reference.

## Which one to ask for

When writing a function that receives a closure, ask for the one that restricts the caller the least:

- `FnOnce`, if you call it only once, like `Option::map`;
- `FnMut`, if you call it several times, like the `map` of iterators;
- `Fn`, if you need to call it from several places at once.

## Ordinary functions fit too

Where a closure is expected, the name of a function will do:

```rust
let words = ["a", "b"];
let owned: Vec<String> = words.iter().map(ToString::to_string).collect();
let lengths: Vec<Option<usize>> = owned.iter().map(String::len).map(Some).collect();
println!("{lengths:?}"); // [Some(1), Some(1)]
```

`Some` works as well, because the variant of an enum with data is a function.

## Storing and returning

In the return of a function, `impl Fn(i32) -> i32` is enough if there is only one closure. To choose between different closures, or to keep several in a list, each one having its own type gets in the way, and the answer is the `dyn` of stage 9:

```rust
let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![
    Box::new(|n| n + 1),
    Box::new(|n| n * 10),
];

let mut value = 1;
for step in &steps {
    value = step(value);
}
println!("{value}"); // 20
```

```bash
cargo run -p s11-closures-and-iterators --example 02_fn_traits
```

Next: [Iterators](03-iterators.md)
