# Stack and heap

## Stack

Each function call gets a block on the stack, the **frame**, with room for its parameters and variables. When the function returns, the frame goes away.

![Each call pushes a frame onto the stack, and returning removes it](diagrams/stack-frames.excalidraw.svg)

Reserving or releasing a frame only means moving a pointer, so it costs almost nothing. In exchange, the compiler has to know the size of every variable in advance. An `i32` takes 4 bytes and a `[u8; 100]` takes 100, and that never changes.

The space is also limited: on Linux, usually 8 MB for the main thread. Endless recursion uses it all up:

```rust
fn dive(depth: u64) -> u64 {
    dive(depth + 1) + 1
}

fn main() {
    println!("{}", dive(0));
}
```

```text
thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

The compiler warns that this function never returns, but it still lets it through.

## Heap

A text typed by the user has no known size at compile time, and it may grow. Values like that go to the heap: the program asks the **allocator** for an area of the size it needs and receives the address.

That flexibility has a price:

- the allocator has to find a free area, which takes more work than moving a pointer;
- reaching the data means following an address, and it may be far from what the processor already has in its cache;
- someone has to give the area back later.

## Who goes where

Variables live on the stack. Some types keep there only a small, fixed-size part that points to the rest on the heap:

| Type | On the stack | On the heap |
|---|---|---|
| `i32`, `f64`, `bool`, `char` | the value | nothing |
| `[i32; 3]`, `(u8, f64)` | all the items | nothing |
| `String` | pointer, length, capacity | the text |
| `Vec<T>` | pointer, length, capacity | the items |
| `Box<T>` | pointer | the value |

`Box` puts any value on the heap and appears in stage 12.

This holds for local variables. An `i32` inside a `Vec<i32>` is on the heap, because it lives where its container keeps it.

```bash
cargo run -p s03-memory --example 01_stack
```

Next: [Inside a String](02-inside-a-string.md)
