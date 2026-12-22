# impl and dyn

There are two ways to say "any type with this trait". They look alike and work in opposite ways.

## impl Trait: one type, known at compile time

In a parameter, it is a shorter way to write a generic:

```rust
use std::fmt::Display;

fn show(item: impl Display) {
    println!("[{item}]");
}

show(3);
show("three");
```

In the return, it hides the concrete type. The function promises only the trait and stays free to change the type later. But it still has to be a single one:

```rust
use std::fmt::Display;

fn pick(short: bool) -> impl Display {
    if short { 1 } else { "one" }
}
```

```text
error[E0308]: `if` and `else` have incompatible types
 --> two_types.rs:4:27
  |
4 |     if short { 1 } else { "one" }
  |                -          ^^^^^ expected integer, found `&str`
  |                |
  |                expected because of this
```

## dyn Trait: any type, found out while running

`dyn Display` is a **trait object**: a value whose type the compiler doesn't know, only that it has the trait. Since its size is unknown too, it always sits behind a pointer, such as `&dyn Display` or `Box<dyn Display>`.

That is what lets you mix types in the same list:

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Square(f64);

impl Shape for Circle {
    fn area(&self) -> f64 { 3.14 * self.0 * self.0 }
}
impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
}

let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
for shape in &shapes {
    println!("{}", shape.area()); // 3.14, then 4
}
```

`Box` puts the value on the heap, and the `Vec` stores pointers of the same size.

Each pointer has two parts: the address of the data and that of a table with the methods of the type, the **vtable**. The call goes through the table to find out which function to run:

![A trait object has a pointer to the data and another to the table of methods](diagrams/vtable.excalidraw.svg)

## Which one to choose

| | generics and `impl` | `dyn` |
|---|---|---|
| type decided | at compile time | while running |
| calls | direct, can be optimized | through the vtable |
| mixing types in a list | no | yes |
| code generated | one version per type | a single one |

Start with generics. Use `dyn` when the types really vary while running, as with plugins or items of a screen.

There is a third way: if you know all the cases in advance, an **enum** is usually simpler, and `match` warns you when one is missing. With `dyn`, anyone can add a type, but adding a method means changing every implementation. With an enum it is the other way around.

Not every trait can become `dyn`. If a method returns `Self` or has generic types, there is no way to build the table. `Clone` is the best-known case.

```bash
cargo run -p s09-generics-and-traits --example 04_impl_and_dyn
```

Now, the [exercises](README.md#exercises).
