# Types

Every variable has a type fixed at compile time. You rarely write it, because the compiler infers it from use. It does need help when more than one type would fit, as in the `parse` of the previous note.

| Kind | Types | Without annotation |
|---|---|---|
| signed integers | `i8` `i16` `i32` `i64` `i128` `isize` | `i32` |
| unsigned integers | `u8` `u16` `u32` `u64` `u128` `usize` | |
| floating point | `f32` `f64` | `f64` |
| boolean | `bool` | |
| character | `char` | |

The number is the size in bits. `usize` is as wide as an address on the machine, 64 bits on current computers, and is used for indexes and lengths.

Literals accept a separator and a suffix: `1_000_000`, `255_u8`, `0xff`, `0b1010`.

A `char` takes 4 bytes and holds any Unicode character. It uses single quotes, and double quotes are for text.

## When the number doesn't fit

A `u8` goes up to 255. Adding 1 to that depends on the profile: in dev the program panics with `attempt to add with overflow`, and in release the value wraps around to 0. If going past the limit is part of the problem, say what should happen:

```rust
let n: u8 = 250;
println!("{}", n.wrapping_add(10));   // 4, wraps around
println!("{}", n.saturating_add(10)); // 255, stops at the limit
println!("{:?}", n.checked_add(10));  // None, there is no answer
```

`None` belongs to `Option`, a stage 6 subject.

## Conversions are explicit

Rust doesn't mix numeric types on its own. Adding an `i32` to an `i64` is an error, even though it would always fit.

```rust
let small: i32 = 7;
let large: i64 = 10;
println!("{}", i64::from(small) + large); // 17
```

`from` only exists for conversions that never lose anything. `as` converts anything, and cuts whatever doesn't fit without warning:

```rust
println!("{}", 1000_i32 as u8); // 232, only the lowest 8 bits remain
println!("{}", 3.99_f64 as i32); // 3, drops the decimals
println!("{}", -5_i32 as u32);  // 4294967291
```

Prefer `from` whenever it compiles.

## Tuples and arrays

A **tuple** groups a fixed number of values that can have different types:

```rust
let point = (3, 4.5);
let (x, y) = point; // takes it apart
println!("{} {x} {y}", point.0);
```

The empty tuple `()`, called **unit**, stands for "no value". It is what a function without a declared return type gives back.

An **array** holds values of the same type, and its length is part of the type:

```rust
let days: [u32; 3] = [31, 28, 31];
let zeros = [0; 100]; // one hundred zeros
println!("{} {}", days[0], zeros.len());
```

An index out of bounds causes a panic instead of reading someone else's memory. For lists that grow there is `Vec`, in stage 7.

```bash
cargo run -p s02-basics --example 02_types
```

Next: [Functions and expressions](03-functions-and-expressions.md)
