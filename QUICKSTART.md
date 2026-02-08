# Quick Start Guide

## Prerequisites

You need Rust installed. If you don't have it:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

## Getting Started

### 1. Navigate to the Projects Directory

```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/projects
ls -la
```

You'll see:
```
p1_guessing_game/
p2_cli_grep_tool/
p3_todo_app/
p4_markdown_parser/
INDEX.md
```

### 2. Start with Project 1 (Guessing Game)

```bash
cd p1_guessing_game
cat README.md          # Read the instructions
cat starter.rs         # See the skeleton code
```

### 3. Try to Implement It

Edit `starter.rs` and fill in the TODOs. Use the hints in the README.

### 4. Test Your Solution

```bash
rustc starter.rs -o guesser
./guesser
```

If you get stuck, check the solution:
```bash
cat solution.rs
rustc solution.rs -o guesser_solution
./guesser_solution
```

### 5. Move to Next Project

When finished with Project 1:
```bash
cd ../p2_cli_grep_tool
cat README.md
# ... repeat the process
```

## Project Checklists

### Project 1: Guessing Game

- [ ] Read README.md
- [ ] Implement RandomGenerator struct
- [ ] Implement input reading
- [ ] Implement comparison logic
- [ ] Test by running the program
- [ ] Compare with solution.rs
- [ ] (Optional) Extend with difficulty levels

### Project 2: Mini Grep

- [ ] Read README.md
- [ ] Implement Config struct
- [ ] Implement search function
- [ ] Implement case-insensitive search
- [ ] Handle command-line arguments
- [ ] Test with test.txt file
- [ ] Run tests: `rustc --test solution.rs && ./solution`

### Project 3: Todo App

- [ ] Read README.md
- [ ] Implement TodoItem struct
- [ ] Implement Todos struct with Vec
- [ ] Implement file save/load
- [ ] Implement add command
- [ ] Implement list, complete, remove commands
- [ ] Test persistence across runs
- [ ] (Optional) Add due dates or priorities

### Project 4: Markdown Parser

- [ ] Read README.md
- [ ] Define Node enum
- [ ] Implement parse_inline for formatting
- [ ] Implement parse function for blocks
- [ ] Implement Display trait for HTML output
- [ ] Write and pass unit tests
- [ ] Test with sample markdown file
- [ ] (Optional) Add link/image support

## Running Tests

For projects with tests (P2 and P4):

```bash
# Run all tests from solution
rustc --test solution.rs -o tests
./tests

# Run tests with output
./tests -- --nocapture

# Run a specific test
./tests test_name
```

## Troubleshooting

### Error: `rustc: command not found`

Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`

### Error: `error[E0425]: cannot find value 'x' in this scope`

You forgot to declare a variable. In Rust, all variables must be declared with `let` or `let mut`.

### Error: `error[E0382]: borrow of moved value`

You're using a variable after it was moved. Either:
1. Use `&` to borrow instead of moving
2. Clone the value with `.clone()`
3. Restructure your code

### Compilation Hangs

Press Ctrl+C to cancel. Check if you have infinite loops in your code.

## Common Commands

```bash
# Compile only (check for errors)
rustc starter.rs

# Compile and run
rustc starter.rs -o program && ./program

# Compile with debug info
rustc -g starter.rs -o program

# Compile all tests
rustc --test starter.rs -o tests

# Check syntax without binary
rustc --crate-type lib starter.rs --edition 2021

# Run with arguments
rustc starter.rs -o program && ./program arg1 arg2
```

## Tips

1. **Use `cargo` for larger projects:** While these use `rustc` directly, Cargo manages dependencies. Learn Cargo after these projects.

2. **Read compiler errors carefully:** Rust's error messages are very helpful. They often tell you exactly what's wrong and how to fix it.

3. **Keep a terminal open:** Have one terminal editing and another compiling/running. Use `cargo watch` for auto-compilation once you learn Cargo.

4. **Reference the Rust Book:** Each project mentions which module from the book to read. Use it!

5. **Test incrementally:** Don't try to implement everything at once. Do one TODO at a time, compile, and test.

6. **Print for debugging:** Use `println!("{:?}", variable)` to debug. Rust doesn't have a built-in debugger in these projects, but this works.

## File Locations

```
/sessions/dreamy-tender-faraday/mnt/Practice/
├── projects/
│   ├── INDEX.md                    # Overview of all projects
│   ├── p1_guessing_game/
│   │   ├── README.md              # Project 1 instructions
│   │   ├── starter.rs             # Your implementation starts here
│   │   └── solution.rs            # Reference solution
│   ├── p2_cli_grep_tool/
│   │   ├── README.md
│   │   ├── starter.rs
│   │   ├── solution.rs
│   │   └── test.txt               # Sample file for grep
│   ├── p3_todo_app/
│   │   ├── README.md
│   │   ├── starter.rs
│   │   └── solution.rs
│   └── p4_markdown_parser/
│       ├── README.md
│       ├── starter.rs
│       └── solution.rs
└── QUICKSTART.md                  # This file
```

## Estimated Time

- **Project 1:** 1-2 hours
- **Project 2:** 2-3 hours
- **Project 3:** 3-4 hours
- **Project 4:** 4-5 hours

**Total:** 10-14 hours over 2-3 weeks

## After These Projects

Try building:
1. A web server (use `std::net`)
2. A CSV parser
3. A file backup tool
4. A log analyzer
5. A simple database

Then explore Cargo and crates.io for more complex projects!

---

Good luck, and enjoy learning Rust! Feel free to customize these projects to match your interests.
