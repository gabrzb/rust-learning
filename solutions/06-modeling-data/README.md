# Solutions: modeling data

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Compiles and prints `Ana 30`. `..ana` only takes the fields that weren't mentioned. Here that is `age`, which is `Copy`, so `ana` remains whole. If `name` came from `ana` too, it would be moved and `ana.name` could no longer be used.

**B.** Prints `one digit`. The first pattern that fits wins, and the `7` arm is never reached. The compiler warns about it.

**C.** Doesn't compile (E0382). `if let` moved the `String` out of `name`. With `if let Some(n) = &name`, it prints `Ana` and then `Some("Ana")`.
