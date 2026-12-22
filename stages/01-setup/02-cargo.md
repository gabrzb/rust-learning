# Cargo

```bash
cargo new hello
cd hello
cargo run
```

`cargo new` creates a working project, already with a Git repository:

```text
hello/
├── .gitignore
├── Cargo.toml     project name, edition and dependencies
└── src/
    └── main.rs    the program starts at `fn main`
```

A library has `src/lib.rs` instead of `main.rs`, and a project can have both. The exercises in this repository are libraries.

## The commands you will use

| Command | When |
|---|---|
| `cargo check` | while writing: looks for errors without producing a binary |
| `cargo run` | to compile and run |
| `cargo test` | to run the tests |
| `cargo build --release` | to produce the optimized version |

Without `--release`, Cargo compiles quickly, skips optimizations and adds debugging information. That is the **dev** profile, and its binary goes to `target/debug`. The **release** profile takes longer to compile and runs much faster, so never measure performance without it.

## Dependencies

Libraries come from [crates.io](https://crates.io). `cargo add rand` writes the dependency to `Cargo.toml`:

```toml
[dependencies]
rand = "0.10.5"
```

`"0.10.5"` accepts later compatible versions, such as 0.10.6, but not 0.11. The exact version chosen goes to `Cargo.lock`, which keeps every machine building the same thing. Commit that file.

## Workspace

The root `Cargo.toml` of this repository groups all the stages in a **workspace**: many packages sharing the same `target` folder and the same `Cargo.lock`. The `-p` flag picks one of them:

```bash
cargo run -p s01-setup --example hello
```

Files in `examples/` are small programs that can use the package's library.

Next: [Clippy and rustfmt](03-clippy-and-rustfmt.md)
