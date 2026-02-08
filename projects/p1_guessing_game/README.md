# Project 1: Guessing Game

## Overview
Build a number guessing game where the program generates a random number and the player tries to guess it. This is the classic Rust intro project that teaches fundamental language concepts.

## What You'll Learn
- **Variables and Mutability** (`let`, `let mut`) — Rust requires explicit mutability
- **Getting Input** — Reading from stdin using `std::io`
- **Loops** (`loop`, `break`) — Control flow patterns in Rust
- **Matching** — Pattern matching with `match` expressions (more powerful than switch statements)
- **Type Conversion** — Parsing strings to integers with `.parse()`
- **Comparison** — Using `std::cmp::Ordering` enum in match expressions
- **Random Number Generation** — Implementing a simple Linear Congruential Generator (LCG) without external crates

## Project Requirements
1. Generate a random number between 1 and 100 using a simple LCG algorithm
2. Loop until the player guesses correctly
3. Read user input from stdin
4. Compare user guess with secret number
5. Provide feedback: "Too small", "Too large", or "You win!"
6. Track and display the number of guesses taken
7. Handle invalid input gracefully (non-numeric input should prompt again)

## Hints
- Use `std::io::stdin().read_line()` for input
- Use `match` with `std::cmp::Ordering` for comparison
- Implement a simple LCG: `next = (a * prev + c) % m`
  - Try: a=1103515245, c=12345, m=2^31, seed=1
- Trim whitespace and parse: `input.trim().parse::<u32>()`
- Use a `loop` with `break` to exit when correct

## Example Run
```
Guess the number!
Please input your guess.
50
Too small!
75
Too large!
87
Too large!
93
Too small!
90
You win! You guessed correctly in 5 tries!
```

## Testing Your Solution
```bash
rustc starter.rs -o guesser
./guesser
```

Then compare your solution with `solution.rs`:
```bash
rustc solution.rs -o guesser_solution
./guesser_solution
```

## Next Steps
- Add difficulty levels (easy: 1-50, hard: 1-1000)
- Add a scoring system (fewer guesses = higher score)
- Save high scores to a file
