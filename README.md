# Learning Rust

A path of 14 stages and 4 projects for people who already program in another language. [Learning Go](https://github.com/gabrzb/golang-learning) follows the same method, with the same projects.

## Contents

- [About Rust](#about-rust)
- [How to study](#how-to-study)
- [How to run](#how-to-run)
- [Folders](#folders)
- [Path](#path)
- [Diagrams](#diagrams)
- [More](#more)
- [License](#license)

## About Rust

Graydon Hoare started Rust as a personal project in 2006, and Mozilla began to sponsor it in 2009. The goal was a language as fast as C++ without its memory bugs. Rust 1.0 came out in 2015, and since 2021 the Rust Foundation supports the project.

A few choices define the language:

- **Memory safety without a garbage collector.** Every value has one owner, and the compiler checks who can read and change it (stages 4, 5 and 10). Using freed memory is a compile error, not a crash in production.
- **No null and no exceptions.** A value that may be missing is an `Option`, and an operation that may fail returns a `Result`. The type tells you, and the compiler makes you handle it.
- **Abstractions that cost nothing extra.** Generics and iterators usually compile to the same code you would write by hand.
- **Concurrency the compiler checks.** Two threads changing the same data without protection don't compile (stage 13).
- **Tools included.** Cargo builds, tests and manages dependencies, `rustfmt` settles code style, and Clippy finds common mistakes.
- **Stable.** Code written for Rust 1.0 is meant to keep compiling. Changes that would break it go into editions, which each project chooses when to adopt.

You find Rust in operating systems (Linux, Android and Windows have parts written in it), in browsers, in network services and in command-line tools such as `ripgrep`.

## How to study

Go through the stages in order. In each one:

1. Read the stage notes and run the examples. Change something and see what the compiler says.
2. Answer "Predict first", where there is one, before running the snippets.
3. Solve the exercises in `src/lib.rs`, replacing each `todo!()` with your solution.
4. Run the stage tests. Open `solutions/` only after you've tried.

After stages 5, 8, 11 and 14, build the project that brings them together.

## How to run

Need to install Rust? Start with [stage 1](stages/01-setup/README.md).

```bash
cargo run -p s04-ownership --example 01_move   # run one example
cargo test -p s04-ownership                    # test your exercises
cargo test -p s04-ownership ex1                # only the first one
```

The tests of the exercises and projects fail until you solve them, so `cargo test` starts out red.

With [Task](https://taskfile.dev):

```bash
task example -- s04-ownership --example 01_move
task test -- s04-ownership
task solutions               # test the solutions, without touching your answers
task check                   # fmt + lint + solutions, before you commit
```

`task --list` shows every task. CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) runs `task ci` on each push to `main` and each pull request. It tests the solutions, not the blank exercises.

## Folders

- `stages/`: the notes, examples and exercises of each stage.
- `projects/`: the four projects, with requirements, tests and a starting point for you to complete.
- `solutions/`: the answers to both. Those of the projects are in `solutions/projects/`.

## Path

### Foundations

- [ ] 1. [Setup](stages/01-setup/README.md): toolchain, Cargo, Clippy, reading errors
- [ ] 2. [Basics](stages/02-basics/README.md): variables, types, expressions, control flow
- [ ] 3. [Memory](stages/03-memory/README.md): stack, heap, inside a `String`
- [ ] 4. [Ownership](stages/04-ownership/README.md): move, `Clone`, `Copy`, `Drop`
- [ ] 5. [Borrowing](stages/05-borrowing/README.md): references, the borrow checker, slices
- [ ] **Project:** [guessing game](projects/01-guessing-game/README.md)

### Building programs

- [ ] 6. [Modeling data](stages/06-modeling-data/README.md): structs, enums, `match`, `Option`
- [ ] 7. [Collections and modules](stages/07-collections-and-modules/README.md): `Vec`, UTF-8, `HashMap`, modules
- [ ] 8. [Errors](stages/08-errors/README.md): `panic!`, `Result`, `?`, error types
- [ ] **Project:** [task manager](projects/02-task-manager/README.md)

### Abstractions

- [ ] 9. [Generics and traits](stages/09-generics-and-traits/README.md): type parameters, traits, `impl` and `dyn`
- [ ] 10. [Lifetimes](stages/10-lifetimes/README.md): annotations, elision, `'static`
- [ ] 11. [Closures and iterators](stages/11-closures-and-iterators/README.md): `Fn` traits, iterators, adapters
- [ ] **Project:** [mini `grep`](projects/03-mini-grep/README.md)

### Beyond the basics

- [ ] 12. [Smart pointers](stages/12-smart-pointers/README.md): `Box`, `Rc`, `RefCell`, `Weak`
- [ ] 13. [Concurrency and async](stages/13-concurrency-and-async/README.md): threads, channels, `Mutex`, `Send` and `Sync`, `async`
- [ ] 14. [Beyond the basics](stages/14-beyond-the-basics/README.md): tests, documentation, macros, `unsafe`
- [ ] **Final project:** [HTTP server](projects/04-http-server/README.md)

## Diagrams

The `.excalidraw.svg` files show up as images in Markdown and carry the original drawing inside. To edit one, open it at [excalidraw.com](https://excalidraw.com) and export it as SVG with the scene embedded.

Colors mean the same thing everywhere: blue is the stack, orange is the heap, green is a borrow, and red is an error or an invalid value. Everything else is gray.

## More

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://rustlings.rust-lang.org)

## License

[MIT](LICENSE)
