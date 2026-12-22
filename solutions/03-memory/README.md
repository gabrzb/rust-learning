# Solutions: memory

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints `24 24` on a 64-bit machine. `size_of_val` measures the part on the stack, and the 1000 letters are on the heap.

**B.** Prints `4 10`. `with_capacity` reserved 10 bytes, and the text uses 4 of them.

**C.** Prints `0 4`. `clear` erases the content and keeps the area reserved, ready for reuse. The area only goes back to the allocator when the `String` is dropped or shrunk.
