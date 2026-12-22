# Solutions: ownership

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Doesn't compile. `a` was moved into the `Vec`, and the `println!` tries to use it afterwards. The error is E0382.

**B.** Compiles and prints `1 2`. An array of `i32` is `Copy`, so `b` is a separate copy and changing one leaves the other alone.

**C.** Compiles and prints:

```text
dropping x
end
dropping y
```

`let _ = ...` doesn't keep the value, which is dropped on that same line. `_y` is an ordinary variable: the underscore only silences the unused variable warning, and the value lives until the end of the scope.
