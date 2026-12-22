# Solutions: errors

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints `-1`. `parse` fails and `unwrap_or` puts the default in its place. The type of `n` tells `parse` what to produce.

**B.** Prints `start` and then `true`. The second `?` leaves the function before `end`.

**C.** Doesn't compile (E0277). `half` returns an `Option`, and `?` can't make a `Result` out of it because there is no error to give. `half(n).ok_or("odd number")?` solves it.
