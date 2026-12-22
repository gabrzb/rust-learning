# Solutions: beyond the basics

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints `6`. `$e:expr` captures the whole expression, so it is worth `(1 + 2) * 2`. In C, where the macro only replaces text, the result would be 5.

**B.** Prints `4`. Each `tt` is a name, a symbol or a whole group between brackets, so `(c d)` counts as one.

**C.** Prints `2`. The pointer is valid, and nobody else uses `n` while it writes.
