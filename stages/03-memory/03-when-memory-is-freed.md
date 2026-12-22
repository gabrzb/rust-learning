# When memory is freed

The stack takes care of itself: the function returns and the frame is gone. The heap has no such natural moment. An area can outlive the function that asked for it:

```rust
fn build() -> String {
    let text = String::from("rust");
    text
}

let received = build();
println!("{received}");
```

The frame of `build` disappears, but the text can't disappear with it, because `received` still points there. Freeing at the end of every function would be wrong.

## What can go wrong

- **Freeing too early:** someone still uses the address and reads whatever is there now (*use after free*).
- **Freeing twice:** the second time may hit an area that already belongs to someone else (*double free*).
- **Never freeing:** the program takes up more and more memory (*leak*).

The first two are behind many security flaws in C and C++ programs. To avoid them, someone has to know exactly when an area stops being used.

## Rust's answer

Each area on the heap belongs to one value on the stack. When that value reaches the end of its scope, the area is freed along with it:

```rust
{
    let text = String::from("rust");
    println!("{text}");
} // the 24 bytes on the stack and the text on the heap are gone
```

In `build`, the three fields go to `received`, which now answers for the text. The area is still freed only once, at the end of the scope of `received`.

For this to work, there can never be two variables answering for the same area. The compiler enforces that, and the rules it uses are the subject of [stage 4](../04-ownership/README.md).

The first two mistakes become compile errors. Leaks are still possible in rare cases, such as the reference cycles of stage 12.

Now, the [exercises](README.md#exercises).
