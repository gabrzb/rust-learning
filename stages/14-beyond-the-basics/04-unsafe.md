# unsafe

The compiler refuses what it can't prove. Sometimes you know something it doesn't, and `unsafe` is how you say "I checked this part".

It doesn't turn off the borrow checker. It only allows five more things:

- following a raw pointer;
- calling an `unsafe` function;
- accessing a mutable `static`;
- implementing an `unsafe` trait, such as `Send`;
- reading a field of a `union`.

```rust
fn main() {
    let n = 5;
    let p = &raw const n;
    println!("{}", *p);
}
```

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe function or block
 --> unsafe_call.rs:4:20
  |
4 |     println!("{}", *p);
  |                    ^^ dereference of raw pointer
```

`*const T` and `*mut T` are **raw pointers**. They can be null, point to freed memory or coexist with others that write to the same place. Creating one is safe. Following it isn't.

## Undefined behavior

If an `unsafe` block breaks the rules of the language, for example with two active `&mut` to the same value, the result is **undefined behavior**. It isn't a panic: the program may work today and corrupt data after an update of the compiler, because the optimizer trusts that it never happens.

## The safe boundary

This function is correct, since the two halves never overlap. But the compiler doesn't look at the values of the indexes:

```rust
fn halves(items: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let middle = items.len() / 2;
    (&mut items[..middle], &mut items[middle..])
}
```

```text
error[E0499]: cannot borrow `*items` as mutable more than once at a time
 --> two_halves.rs:3:33
  |
1 | fn halves(items: &mut [i32]) -> (&mut [i32], &mut [i32]) {
  |                  - let's call the lifetime of this reference `'1`
2 |     let middle = items.len() / 2;
3 |     (&mut items[..middle], &mut items[middle..])
  |     ----------------------------^^^^^-----------
  |     |     |                     |
  |     |     |                     second mutable borrow occurs here
  |     |     first mutable borrow occurs here
  |     returning this value requires that `*items` is borrowed for `'1`
```

With `unsafe`, you take on the proof:

```rust
fn halves(items: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let length = items.len();
    let middle = length / 2;
    let start = items.as_mut_ptr();
    // SAFETY: `middle <= length`, so both parts are inside the slice, and they
    // don't overlap. `items` stays borrowed while the result exists.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, middle),
            std::slice::from_raw_parts_mut(start.add(middle), length - middle),
        )
    }
}

let mut numbers = [1, 2, 3, 4, 5];
let (left, right) = halves(&mut numbers);
left[0] = right[2];
println!("{numbers:?}"); // [5, 2, 3, 4, 5]
```

Whoever calls `halves` doesn't write `unsafe` and can't cause a problem, no matter what they pass. That is the pattern to follow: a small `unsafe` block, wrapped in a function that guarantees the conditions.

![The unsafe block is inside a function that checks the conditions, and the rest of the program only sees the safe side](diagrams/safe-boundary.excalidraw.svg)

`Vec`, `Rc`, `Mutex` and much of the standard library are made this way. This function already exists there too, as `split_at_mut`.

## unsafe functions

If the function can't check something, it passes on the responsibility. It is marked with `unsafe fn`, and the documentation has a `# Safety` section with what the caller must guarantee:

```rust
/// Returns the item without checking the index.
///
/// # Safety
///
/// `index` must be less than `items.len()`.
unsafe fn fast_get(items: &[i32], index: usize) -> i32 {
    // SAFETY: the caller guarantees that the index is valid.
    unsafe { *items.as_ptr().add(index) }
}

let items = [10, 20, 30];
// SAFETY: 1 is less than 3.
println!("{}", unsafe { fast_get(&items, 1) }); // 20
```

The `// SAFETY:` comment is a custom worth keeping. If you can't write it, the block probably isn't correct.

## Talking to C

Functions from other languages come through an `extern` block. The compiler can't check what is on the other side:

```rust
unsafe extern "C" {
    safe fn sqrt(x: f64) -> f64;
}

println!("{}", sqrt(9.0)); // 3
```

`safe` is your promise that no argument can cause a problem. Even a simple function may not deserve it: the `abs` of C is undefined for the smallest integer, which has no positive counterpart. Without `safe`, each call needs `unsafe`.

## Before writing one

Look for a safe function that does the same, and measure whether the gain exists. When you do write it, run the tests with [Miri](https://github.com/rust-lang/miri), a tool that executes the program step by step and detects many cases of undefined behavior.

```bash
cargo run -p s14-beyond-the-basics --example 04_unsafe
```

Now, the [exercises](README.md#exercises).
