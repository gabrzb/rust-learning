# Solutions: closures and iterators

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints only `end`. `map` is lazy and nobody asked for the items. The compiler warns about it. To print, use a `for`.

**B.** Prints `5`. The closure borrows `total` as `&mut` until its last call, and after that the variable is free again.

**C.** Prints `1 2 3 4 5 6 -> Some(6)`. `nth(1)` asks for the second item that passes the filter, and nothing after the 6 is generated, even though the range is endless.
