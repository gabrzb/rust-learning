# Solutions: smart pointers

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints `3 2 true`. `_c` leaves with the block and the counter goes down. `==` compares the texts, not the addresses. For addresses there is `Rc::ptr_eq`.

**B.** Prints `2 true`. While `r` exists, nobody can get a mutable borrow. The `borrow_mut` of the second line had already ended with the line itself.

**C.** Doesn't compile (E0382). `Box` has a single owner, even with an integer inside, so `let b = a` is a move.
