# Solutions: generics and traits

The code exercises are solved in [lib.rs](lib.rs).

## Predict first

**A.** Doesn't compile (E0308). Both fields use the same `T`, which was fixed as an integer by `a`. With `Pair<A, B>`, each one could have its own type.

**B.** Prints `Hi, Tom`. `greet` comes from the trait and calls the `name` that `Cat` implements. `Cat` has no fields, so its name is already a value.

**C.** Prints `1 two 3.5`. Without `dyn`, the list would need a single type. The annotation on `items` is what turns each `Box` into a trait object.
