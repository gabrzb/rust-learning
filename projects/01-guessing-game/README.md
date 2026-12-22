# Project: guessing game

The program picks a number from 1 to 100 and the player tries to find it. It uses what you saw in stages 1 to 5, plus reading from the keyboard.

```text
I'm thinking of a number from 1 to 100.
Your guess: 50
Too high!
Your guess: abc
Please type a whole number.
Your guess: 25
Too low!
Your guess: 37
You got it in 3 tries!
```

## Requirements

1. The number changes on every run.
2. After each guess, say whether it was `Too low!` or `Too high!`.
3. Something that isn't a number gets a message, doesn't count as a try and doesn't end the program.
4. On a correct guess, show the number of tries and finish. With a single one, write `1 try`.
5. If the input ends (Ctrl+D in the terminal), finish without looping forever.

## Where to start

Solve the two functions in [src/lib.rs](src/lib.rs) first, which have tests. Then write the game in [src/main.rs](src/main.rs).

```bash
cargo test -p guessing-game
cargo run -p guessing-game
```

## Hints

Open one at a time, only if you get stuck.

<details>
<summary>Picking the number</summary>

The standard library has no random numbers. Add the most used crate for that:

```bash
cargo add rand -p guessing-game
```

`rand::random_range(1..=100)` returns a random number in that range.

</details>

<details>
<summary>Reading a line</summary>

```rust
let mut line = String::new();
let bytes = std::io::stdin().read_line(&mut line).unwrap();
```

`read_line` adds to the text it receives, including the line break. That is why it asks for a `&mut String`. It returns how many bytes it read, and 0 means the input is over.

</details>

<details>
<summary>The prompt doesn't show up before typing</summary>

`print!` waits for a line break before sending the text to the terminal. To send it right away:

```rust
use std::io::Write;

print!("Your guess: ");
std::io::stdout().flush().unwrap();
```

</details>

<details>
<summary>Handling text that isn't a number</summary>

`unwrap` would stop the program. This form gives you the number or skips to the next round of the loop:

```rust
let Ok(guess) = line.trim().parse::<u32>() else {
    println!("Please type a whole number.");
    continue;
};
```

Stage 6 explains `let else`, and stage 8 explains `Ok`.

</details>

<details>
<summary>The second guess is always rejected</summary>

See what is in `line` after the second read. Creating the `String` inside the loop, or calling `clear` before reading, solves it.

</details>

## Checking it

Besides the tests, play one round trying each of these: text, an empty line, a negative number, and Ctrl+D in the middle of the game.

## Going further

- Limit the number of tries.
- Ask whether the player wants another round.
- Swap roles: you think of the number and the program guesses. How many tries does it need at most?

The solution is in [solutions/projects/01-guessing-game](../../solutions/projects/01-guessing-game).
