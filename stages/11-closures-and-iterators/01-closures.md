# Closures

```rust
let double = |n: i32| n * 2;
let area = |width: f64, height: f64| {
    let result = width * height;
    result
};

println!("{} {}", double(4), area(2.0, 3.5)); // 8 7
```

The parameters go between bars. With a single expression, the braces are optional. The types can be left out almost always, because the compiler finds them in the first use. After that they are fixed: the same closure can't take an integer now and a text later.

## Seeing what is around

What sets a closure apart from a function is that it **captures** variables from where it was created:

```rust
let limit = 10;
let above = |n: i32| n > limit;
println!("{} {}", above(3), above(30)); // false true
```

A `fn` couldn't use `limit` without receiving it as a parameter.

The capture follows the ownership rules, and the compiler picks the lightest form that works:

| The closure | Captures by |
|---|---|
| only reads the variable | `&` |
| changes it | `&mut` |
| gives it away or consumes it | move |

So the closure is also a borrow, with the usual effects:

```rust
let mut names = vec![String::from("Ana")];
let mut register = |name: &str| names.push(name.to_string());

register("Bia");
register("Caio");
println!("{}", names.len()); // 3: `register` isn't used after this point
```

Between creating `register` and its last use, `names` is borrowed as `&mut` and nobody else can touch it. The closure itself is `mut` because calling it changes something it holds.

## move

Sometimes the closure needs to outlive the place where it was born. When returning one, borrowing isn't enough:

```rust
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function
 --> needs_move.rs:2:5
  |
2 |     |x| x + n
  |     ^^^     - `n` is borrowed here
  |     |
  |     may outlive borrowed value `n`
```

With `move`, the closure becomes the owner of everything it captures:

```rust
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

let add_five = adder(5);
println!("{}", add_five(10)); // 15
```

Values that are `Copy`, such as `n`, are copied. The others are moved, and the original variable can no longer be used.

```bash
cargo run -p s11-closures-and-iterators --example 01_closures
```

Next: [Fn, FnMut and FnOnce](02-fn-traits.md)
