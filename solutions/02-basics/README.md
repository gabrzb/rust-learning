# Solutions: basics

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints `inner` and then `10`. The `x` inside the block hides the outer one only until the closing brace.

**B.** Doesn't compile (E0308). One side of the `if` is text and the other is a number, and `size` needs a single type.

**C.** Prints `44 -1`. 300 is 256 + 44, and only the lowest 8 bits fit in a `u8`. Converting a decimal to an integer cuts toward zero, without rounding.
