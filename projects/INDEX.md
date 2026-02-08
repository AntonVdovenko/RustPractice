# Rust Learning Projects for Python ML Engineers

This directory contains 4 progressive mini-projects designed to teach Rust fundamentals to engineers with Python experience. Each project builds on previous concepts and increases in complexity.

## Project Structure

All projects follow this pattern:
- `README.md` — Instructions, learning objectives, hints, and examples
- `starter.rs` — Skeleton code with TODOs for students to implement
- `solution.rs` — Complete working reference solution

Each project compiles with:
```bash
rustc starter.rs -o program_name && ./program_name
```

---

## Project 1: Guessing Game
**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/projects/p1_guessing_game/`

**Difficulty:** Beginner (after Module 03 of The Rust Book)

**Concepts:**
- Variables and mutability (`let`, `let mut`)
- Getting user input (`std::io::stdin()`)
- Loops and control flow (`loop`, `break`)
- Pattern matching (`match` with `Ordering`)
- Type conversion (`.parse()`)
- Random number generation (custom LCG without external crates)

**What You Build:** An interactive number guessing game that generates a random number 1-100 and gives feedback until the player guesses correctly.

**Files:**
- `starter.rs` — Skeleton with TODOs for: RandomGenerator struct, input handling, comparison logic
- `solution.rs` — Complete working game with system time-based RNG
- `README.md` — Full instructions and hints

**Learning Time:** 1-2 hours

---

## Project 2: Mini Grep
**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/projects/p2_cli_grep_tool/`

**Difficulty:** Intermediate (after Module 05 of The Rust Book)

**Concepts:**
- Command-line argument parsing (`std::env::args()`)
- File I/O (`std::fs::read_to_string()`)
- Error handling with `Result<T, E>` and the `?` operator
- Structs and `impl` blocks
- Iterators (`.enumerate()`, `.filter()`)
- String methods (`.lines()`, `.contains()`, `.trim()`)
- Pattern matching for errors

**What You Build:** A simplified `grep` tool that searches for a pattern in a file, prints matching lines with line numbers, and supports case-insensitive search.

**Files:**
- `starter.rs` — Skeleton with TODOs for: Config struct, search functions, error handling
- `solution.rs` — Complete working grep with tests
- `test.txt` — Sample file for testing
- `README.md` — Full instructions and hints

**Learning Time:** 2-3 hours

---

## Project 3: Todo CLI App
**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/projects/p3_todo_app/`

**Difficulty:** Intermediate (after Module 06 of The Rust Book)

**Concepts:**
- Custom structs with multiple fields
- Traits (Display, custom methods)
- Vec collections and common methods
- Pattern matching for command dispatch
- File I/O for persistence
- Ownership and borrowing
- Error handling with `Box<dyn Error>`
- Iterators (`.filter()`, `.find()`)
- String parsing and formatting

**What You Build:** A persistent command-line todo list application with commands to add, list, complete, and remove tasks. Data is saved to a text file.

**Files:**
- `starter.rs` — Skeleton with TODOs for: TodoItem struct, Todos collection, save/load logic
- `solution.rs` — Complete working todo app with all commands
- `README.md` — Full instructions and hints

**Learning Time:** 3-4 hours

---

## Project 4: Markdown Parser
**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/projects/p4_markdown_parser/`

**Difficulty:** Advanced (after Module 08 of The Rust Book)

**Concepts:**
- Enum variants for AST nodes
- Trait implementation (`impl Display`)
- Sophisticated pattern matching
- Character-by-character string iteration
- Complex parsing logic and recursion
- Comprehensive unit testing (`#[test]`, `#[cfg(test)]`)
- Ownership with parsed data
- String escaping and HTML generation

**What You Build:** A parser that converts a subset of Markdown (headings, bold, italic, code, lists, code blocks) to HTML with proper formatting and inline element handling.

**Files:**
- `starter.rs` — Skeleton with TODOs for: Node enum, parse_inline, parse, and test stubs
- `solution.rs` — Complete working parser with comprehensive tests
- `README.md` — Full instructions, examples, and hints

**Learning Time:** 4-5 hours

---

## Recommended Learning Path

1. **Start with Project 1 (Guessing Game)**
   - Teaches basic syntax and control flow
   - No file I/O or complex structures
   - ~1-2 hours

2. **Move to Project 2 (Mini Grep)**
   - Introduces command-line args and file I/O
   - Teaches error handling
   - Requires understanding structs
   - ~2-3 hours

3. **Continue with Project 3 (Todo App)**
   - Brings together structs, Vec, and file persistence
   - Teaches trait implementation
   - Introduces more complex error handling
   - ~3-4 hours

4. **Finish with Project 4 (Markdown Parser)**
   - Advanced parsing and AST construction
   - Teaches sophisticated pattern matching
   - Introduces comprehensive testing
   - ~4-5 hours

**Total Learning Time:** 10-14 hours (spread across multiple sessions)

---

## Key Rust Concepts by Project

| Concept | P1 | P2 | P3 | P4 |
|---------|----|----|----|----|
| Variables & Mutability | X | | | |
| Functions | X | X | X | X |
| Control Flow | X | X | X | X |
| Pattern Matching | X | X | X | X |
| Ownership | | X | X | X |
| Borrowing | | X | X | X |
| Structs | | X | X | X |
| Traits | | | X | X |
| Enums | X | X | X | X |
| Collections (Vec) | | X | X | X |
| String Methods | X | X | X | X |
| File I/O | | X | X | X |
| Error Handling | | X | X | X |
| Iterators | | X | X | X |
| Testing | | X | | X |

---

## Python to Rust Translations

For Python ML Engineers, here are common translation patterns:

| Python | Rust | Project |
|--------|------|---------|
| `input()` | `std::io::stdin().read_line()` | P1 |
| `if x > y: ...` | `match x.cmp(&y) { ... }` | P1 |
| `for i, item in enumerate(list):` | `iter.enumerate()` | P2, P3, P4 |
| `with open(file) as f: ...` | `std::fs::read_to_string()` | P2 |
| `class TodoItem:` | `struct TodoItem { ... }` | P3 |
| `def method(self):` | `impl MyStruct { fn method(&self) }` | P3 |
| `result.get()` | `result.ok()` or `result?` | P2 |
| List comprehension | `.iter().filter().map()` | P2, P3 |
| `__str__` method | `impl Display` trait | P3 |
| Exception handling | `Result<T, E>` and `?` operator | P2 |

---

## Tips for Learning

1. **Read the README first** — Each project explains what you'll learn
2. **Understand the TODOs** — They guide your implementation
3. **Try before looking at solution** — Attempt the implementation yourself
4. **Compile often** — Rust's compiler is your friend; listen to its suggestions
5. **Run tests** — Execute `rustc --test solution.rs` to see working tests
6. **Modify solutions** — Try extending features after completing the basic version

---

## Common Compilation Commands

```bash
# Compile and run
rustc starter.rs -o program && ./program

# Compile with tests
rustc --test starter.rs -o tests && ./tests

# Check syntax without building
rustc --crate-type lib starter.rs

# Compile with debugging info
rustc -g starter.rs
```

---

## Progression Difficulty

```
Beginner        Intermediate          Advanced
   |                |                    |
   P1               P2, P3               P4
   |________________|___________________|

   Syntax            File I/O            Parsing
   Control Flow      Error Handling      Complex Logic
   Patterns          Collections         Traits
                     Structs             Tests
```

---

## Next Steps After These Projects

After completing all 4 projects, consider:

1. **Web Development**
   - Axum web framework
   - Build a web version of the todo app

2. **Systems Programming**
   - File compression tool
   - Process management utilities

3. **Data Processing**
   - CSV parser with filtering
   - JSON processor for ML pipelines

4. **Concurrency**
   - Multi-threaded grep with rayon
   - Async todo server

5. **Performance**
   - Benchmark markdown parser
   - Optimize with profiling tools

---

## Resources

- The Rust Book: https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- Standard Library Docs: https://doc.rust-lang.org/std/
- Rustlings: Interactive Rust learning

---

## Support & Debugging

Each solution includes:
- Clear comments explaining the approach
- Tests demonstrating correct behavior
- Example usage in the README
- Hints for each TODO

If stuck:
1. Read the README section again
2. Check the solution for that specific function
3. Run the tests to understand expected behavior
4. Review the Rust Book chapter mentioned in the difficulty level
