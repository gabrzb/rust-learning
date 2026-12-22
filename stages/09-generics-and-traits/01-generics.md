# Generics

`<T>` declares a type to be chosen by whoever calls the function. This first attempt fails:

```rust
fn largest<T>(items: &[T]) -> &T {
    let mut largest = &items[0];
    for item in items {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> no_bound.rs:4:17
  |
4 |         if item > largest {
  |            ---- ^ ------- &T
  |            |
  |            &T
```

`T` could be anything, including something without an order. The compiler checks the function once, for every possible type, so it only accepts operations that you guarantee exist. That guarantee is called a **bound**:

```rust
fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut largest = &items[0];
    for item in items {
        if item > largest {
            largest = item;
        }
    }
    largest
}

println!("{}", largest(&[3, 8, 5]));       // 8
println!("{}", largest(&["b", "c", "a"])); // c
```

`PartialOrd` is the trait behind `<` and `>`. If you know C++ templates, this is the big difference: the error shows up in the definition of the function, not in the middle of its use.

## In structs and enums

```rust
#[derive(Debug)]
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A, B> {
    fn swap(self) -> Pair<B, A> {
        Pair { first: self.second, second: self.first }
    }
}

println!("{:?}", Pair { first: 1, second: "one" }.swap());
```

The `<A, B>` right after `impl` declares the types, and the one after `Pair` uses them. You can also write methods for a single case, such as `impl Pair<f64, f64>`, and they only exist for that type.

## What it costs

Nothing while running. For each type used, the compiler generates a version of the function, as if you had written it by hand. This is called **monomorphization**:

![A generic function becomes one version for each type used](diagrams/monomorphization.excalidraw.svg)

The price is paid in compile time and in the size of the binary.

## When the compiler can't guess

The type usually comes from the arguments. When nothing reveals it, say which one you want in the variable or in the call:

```rust
let a: i32 = "42".parse().unwrap();
let b = "42".parse::<i32>().unwrap();
println!("{}", a == b); // true
```

The `::<>` form is known as the **turbofish**.

```bash
cargo run -p s09-generics-and-traits --example 01_generics
```

Next: [Traits](02-traits.md)
