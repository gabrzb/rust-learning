# Solutions: borrowing

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Compiles and prints `3`. The last use of `r` is on the third line, so the borrow is over when `n` changes.

**B.** Doesn't compile (E0503). `r` is used after `n += 1`, so it was still borrowing `n` at that point. The lines are the same as in A, in another order.

**C.** Doesn't compile (E0505). `drop` receives `text` by move while `part` still points into it.
