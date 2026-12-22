# Toolchain

Install Rust with [rustup](https://rustup.rs), which manages compiler versions. On Linux you also need a linker, which comes with `gcc`.

```bash
rustc --version   # the compiler
cargo --version   # the project tool
```

If the terminal doesn't find the commands right after installing, open a new one.

| Program | What it does |
|---|---|
| `rustup` | installs and updates Rust |
| `rustc` | compiles one crate |
| `cargo` | creates projects, fetches dependencies, calls `rustc`, runs tests |
| `clippy` | points out common mistakes and clumsy code |
| `rustfmt` | formats the code |

A **crate** is the unit the compiler works on: a program or a library. Day to day you talk to `cargo` and rarely call `rustc` yourself.

## From source to binary

![rustc checks types and borrows, LLVM optimizes and the linker produces the binary](diagrams/source-to-binary.excalidraw.svg)

Types and borrows are checked before any machine code exists. Once a program passes, those checks cost nothing while it runs. The result is a native executable that doesn't need Rust installed on the machine where it runs.

## Updates and documentation

A new stable version comes out every six weeks, and `rustup update` installs it. Code that compiles today should keep compiling on later versions. Changes that would break it are grouped into **editions**, and each project picks its own in `Cargo.toml`. This repository uses 2024.

rustup also installs the documentation for offline use:

```bash
rustup doc --std    # standard library
rustup doc --book   # the official book
```

Next: [Cargo](02-cargo.md)
