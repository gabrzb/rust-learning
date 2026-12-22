# Modules

A module groups code and decides what the outside can see:

```rust
mod bank {
    pub struct Account {
        balance: u32,
    }

    impl Account {
        pub fn new() -> Self {
            Self { balance: 0 }
        }

        pub fn deposit(&mut self, amount: u32) {
            self.balance += amount;
            log("deposit");
        }
    }

    fn log(action: &str) {
        println!("{action}");
    }
}

let mut account = bank::Account::new();
account.deposit(50);
```

Everything is private until you write `pub`, including each field of a public struct. The variants of a public enum are all public.

With this `main`, the balance is protected:

```rust
fn main() {
    let mut account = bank::Account::new();
    account.balance = 1_000_000;
}
```

```text
error[E0616]: field `balance` of struct `Account` is private
  --> private.rs:15:13
   |
15 |     account.balance = 1_000_000;
   |             ^^^^^^^ private field
```

Since only the module can touch `balance`, any rule about it needs checking in a single place. Code inside the same module, and in modules nested in it, sees everything.

## In separate files

`mod bank;`, with a semicolon, tells the compiler to load the module from another file. In a crate with these files:

```text
src/
├── main.rs           mod bank;
├── bank.rs           pub mod card;  pub struct Account
└── bank/
    └── card.rs       pub struct Card
```

the modules form this tree:

![The crate is the root; bank is a child of the crate and card is a child of bank](diagrams/module-tree.excalidraw.svg)

Files don't enter the project by just being in the folder. Someone has to declare them with `mod`, once. If you create a file and the compiler ignores it, that line is missing.

You may also find `bank/mod.rs` instead of `bank.rs`. It is the older form and works the same.

## Paths and use

An item is reached by its path in the tree. `crate::` starts at the root, `super::` goes up one level, and `use` creates a shortcut:

```rust
mod bank {
    pub mod card {
        pub struct Card;
        pub fn issue() -> Card { super::check(); Card }
    }
    fn check() { println!("checked"); }
}

use bank::card::{self, Card};

let new: Card = card::issue();
```

`use` doesn't load anything. It only shortens a path that already exists.

A `pub use` also shows the item to the outside at that shorter path. This lets you organize files one way and offer another to whoever uses the library.

## Visibility levels

| Written | Who sees it |
|---|---|
| nothing | the module itself and those inside it |
| `pub(crate)` | the whole crate |
| `pub` | everyone who can reach the module |

Start private and open up when there is a need. The compiler tells you when something is missing, but not when there is too much.

## Program and library in one package

With `src/lib.rs` and `src/main.rs`, there are two crates. `main.rs` uses the library by the name of the package, with hyphens turned into underscores, as in `use guessing_game::hint;`. Keeping the logic in the library lets the tests in `tests/` reach it, since they are outside crates and only see what is `pub`.

Now, the [exercises](README.md#exercises).
