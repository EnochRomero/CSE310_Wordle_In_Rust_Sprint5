# Terminal Wordle

A command-line Wordle-style game written in Rust. The player has six attempts to guess a hidden five-letter word. Each guess is checked and displayed with `G` for a correct letter in the correct position, `Y` for a letter in the word but in the wrong position, and `X` for a letter that is not in the word.

## Instructions for Build and Use

Steps to build and/or run the software:

1. Install the Rust toolchain, including Cargo, from [rustup.rs](https://rustup.rs/).
2. Open a terminal in the project directory.
3. Build the project with `cargo build`.
4. Run the game with `cargo run`.

Instructions for using the software:

1. When prompted, enter a valid five-letter word in lowercase or uppercase.
2. Review the result symbols after each guess: `G` means correct position, `Y` means the letter appears elsewhere, and `X` means the letter is absent.
3. Continue guessing until you find the word or use all six attempts. The current secret word is `crane`.

## Development Environment

To recreate the development environment, you need the following software and/or libraries:

* Rust toolchain with Cargo; the project uses Rust edition 2021.
* No external crates or third-party libraries are required.
* A terminal capable of running a Rust command-line program.

## Useful Websites to Learn More

I found these websites useful in developing this software:

* [The Rust Programming Language](https://doc.rust-lang.org/book/) - Rust language concepts and syntax.
* [Rust Standard Library Documentation](https://doc.rust-lang.org/std/) - Documentation for standard library types and functions used by the game.
* [The Cargo Book](https://doc.rust-lang.org/cargo/) - Building and running Rust projects with Cargo.

## Future Work

The following items I plan to fix, improve, and/or add to this project in the future:

* [ ] Choose a random secret word instead of using the fixed word `crane`.
* [ ] Add terminal colors to make correct, misplaced, and absent letters easier to recognize.
* [ ] Add game statistics, such as wins, losses, and average attempts.
