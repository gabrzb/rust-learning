# Learning Rust

A path of 14 stages and 4 projects for people who already program in another language.

## How to study

1. Read the stage notes and run the examples. Change something and see what the compiler says.
2. Solve the exercises in `src/lib.rs`, replacing each `todo!()` with your solution.
3. Run the stage tests. Open `solutions/` only after you've tried.

```bash
cargo run -p s04-ownership --example 01_move   # run one example
cargo test -p s04-ownership                    # test your exercises
```

Need to install Rust? Start with [stage 1](stages/01-setup/README.md).

## Folders

- `stages/`: the notes, examples and exercises of each stage.
- `projects/`: the four projects, with requirements, tests and a starting point for you to complete.
- `solutions/`: the answers to both. Those of the projects are in `solutions/projects/`.

## Path

- [ ] 1. [Setup](stages/01-setup/README.md)
- [ ] 2. [Basics](stages/02-basics/README.md)
- [ ] 3. [Memory](stages/03-memory/README.md)
- [ ] 4. [Ownership](stages/04-ownership/README.md)
- [ ] 5. [Borrowing](stages/05-borrowing/README.md)
- [ ] **Project:** [guessing game](projects/01-guessing-game/README.md)
- [ ] 6. [Modeling data](stages/06-modeling-data/README.md)
- [ ] 7. [Collections and modules](stages/07-collections-and-modules/README.md)
- [ ] 8. [Errors](stages/08-errors/README.md)
- [ ] **Project:** [task manager](projects/02-task-manager/README.md)
- [ ] 9. [Generics and traits](stages/09-generics-and-traits/README.md)
- [ ] 10. [Lifetimes](stages/10-lifetimes/README.md)
- [ ] 11. [Closures and iterators](stages/11-closures-and-iterators/README.md)
- [ ] **Project:** [mini `grep`](projects/03-mini-grep/README.md)
- [ ] 12. [Smart pointers](stages/12-smart-pointers/README.md)
- [ ] 13. [Concurrency and async](stages/13-concurrency-and-async/README.md)
- [ ] 14. [Beyond the basics](stages/14-beyond-the-basics/README.md)
- [ ] **Final project:** HTTP server

Stages get a link as they are finished.

## Diagrams

The `.excalidraw.svg` files show up as images in Markdown and carry the original drawing inside. To edit one, open it at [excalidraw.com](https://excalidraw.com) and export it as SVG with the scene embedded.

Colors mean the same thing everywhere: blue is the stack, orange is the heap, green is a borrow, and red is an error or an invalid value. Everything else is gray.
