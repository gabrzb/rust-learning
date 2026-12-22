# Solutions: concurrency and async

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Prints `2 1`. An integer is `Copy`, so `move` took a copy to the thread, and the `n` in `main` didn't change.

**B.** Prints `3`. The values wait in the queue even after the senders are gone. Without the two `drop`s, `iter()` would wait forever.

**C.** Prints `40`. `scope` waits for the four threads, and after that `into_inner` takes the value out of the `Mutex`, with no need to lock.
