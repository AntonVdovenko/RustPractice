# Module 01: Getting Started with Rust

A comprehensive learning module designed for Python ML Engineers learning Rust from scratch.

## Structure

```
01_getting_started/
├── notes.md                    # Complete learning material
├── exercises/                  # Your coding challenges
│   ├── e01_variables.rs
│   ├── e02_functions.rs
│   ├── e03_control_flow.rs
│   ├── e04_types.rs
│   └── e05_fizzbuzz.rs
├── solutions/                  # Reference implementations
│   ├── e01_variables.rs
│   ├── e02_functions.rs
│   ├── e03_control_flow.rs
│   ├── e04_types.rs
│   └── e05_fizzbuzz.rs
└── README.md                   # This file
```

## Learning Path

### 1. Read the Notes

Start with `notes.md`. It covers:

- **Installing Rust** — rustup, cargo, rustc
- **Hello World** — Anatomy of a Rust program with Python comparisons
- **Variables & Mutability** — `let` vs `let mut` (key difference from Python!)
- **Data Types** — Integers (i32, u64, etc.), floats, booleans, chars, strings (&str vs String)
- **Type System** — Inference vs explicit annotation
- **Constants** — `const` vs `let`
- **Functions** — Parameters, return types, implicit returns
- **Control Flow** — if/else as expressions, loops, ranges, match
- **Shadowing** — Rebinding variables
- **Comments** — Single-line, multi-line, documentation

**Key Features:**
- Side-by-side Python ↔ Rust comparisons throughout
- Real code examples
- Tables for quick reference
- Focus on what's different from Python

### 2. Work Through Exercises

Complete the exercises in order:

#### e01_variables.rs
**Focus:** Variable declaration, mutability, type annotations
- Fix immutability errors
- Add `mut` keyword where needed
- Correct type mismatches
- Practice shadowing

**How to work on it:**
```bash
# Read the file and understand what needs fixing
cat exercises/e01_variables.rs

# Try to compile it (errors are your guide!)
rustc exercises/e01_variables.rs

# Read the compiler errors carefully
# Make changes based on error messages
# Keep trying until it compiles!

# Once it compiles, run it
./e01_variables
```

#### e02_functions.rs
**Focus:** Function signatures, parameters, return types
- Write functions with explicit parameter types
- Understand implicit return (expressions without semicolons)
- Use `format!()` for string building
- Practice if/else expressions

#### e03_control_flow.rs
**Focus:** if/else, loops, pattern matching
- Use if/else expressions to compute values
- Implement loops (for, while)
- Work with ranges
- Build the foundation for FizzBuzz

#### e04_types.rs
**Focus:** Type annotations, casting, conversions
- Practice explicit type annotations
- Learn type casting with `as`
- Understand &str vs String
- Work with numeric conversions

#### e05_fizzbuzz.rs
**Focus:** Putting it all together
- Complete FizzBuzz implementation
- Demonstrates functions, loops, conditionals, and strings
- Includes extension challenges for advanced learners

### 3. Check Solutions

Once you finish an exercise:

1. Try your best to solve it first
2. Don't peek at the solution immediately
3. If stuck after 15-20 minutes, check the relevant section in `notes.md`
4. Still stuck? Review the solution file
5. Understand *why* the solution works

## Key Concepts for Python Developers

### Mutability is Explicit

**Python:**
```python
x = 5
x = 10  # Just works
```

**Rust:**
```rust
let x = 5;
x = 10;  // Error! x is immutable

let mut y = 5;
y = 10;  // OK
```

### Types are Explicit and Required

**Python:**
```python
def add(a, b):
    return a + b
```

**Rust:**
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### Strings are Complicated

**Python:**
```python
s = "hello"  # All strings are the same
```

**Rust:**
```rust
let s1: &str = "hello";           // String slice (borrowed)
let s2: String = String::from("hello");  // Owned string
let s3 = "hello".to_string();     // Convert &str to String
```

### Semicolons Matter!

**Python:**
```python
def add(a, b):
    return a + b
```

**Rust:**
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon! This is the return value
}

fn add_with_semi(a: i32, b: i32) {
    a + b;  // Semicolon! This discards the value, returns ()
}
```

### Everything is an Expression

**In Rust, even `if` returns values:**

```rust
let result = if x > 0 { "positive" } else { "non-positive" };
```

## Compilation Guide

### Compiling and Running

```bash
# Compile to an executable
rustc exercises/e01_variables.rs

# Run it
./e01_variables

# Or compile with a specific output name
rustc exercises/e01_variables.rs -o my_program
./my_program
```

### Reading Compiler Errors

Rust's compiler is your friend! It gives detailed errors:

```
error[E0308]: mismatched types
  --> exercises/e01_variables.rs:10:17
   |
10 | let count: i32 = "42";
   |            ---   ^^^^ expected `i32`, found `&str`
```

This tells you:
- **What's wrong:** Type mismatch
- **Where:** Line 10, character 17
- **The issue:** You said `i32` but provided a `&str`
- **The fix:** Either change the type or change the value

### Debugging Tips

1. **Read the full error message** — Rust gives you hints!
2. **Errors are sequential** — Fix the first error, recompile, and see what's next
3. **Use `rustc --edition 2021`** — If you see edition warnings
4. **Check variable scope** — `{` and `}` create new scopes
5. **Remember semicolons** — They turn expressions into statements

## Extension Challenges

### After e05_fizzbuzz

1. **Modify FizzBuzz:**
   - Add more divisors (7, 11, etc.)
   - Generate a summary of counts
   - Make it parameterized for different ranges

2. **Create New Programs:**
   - Fibonacci sequence (iterative)
   - Prime number checker
   - Temperature converter (Celsius ↔ Fahrenheit)
   - Collatz conjecture

3. **Explore Concepts:**
   - Read about ownership (preview of Module 02)
   - Read about error handling (Result, Option)
   - Learn about match patterns

## Expected Compilation Results

All solution files should compile and run without errors:

```bash
cd solutions
rustc e01_variables.rs && ./e01_variables  # Should print: x = 6, y = 15, etc.
rustc e02_functions.rs && ./e02_functions  # Should print: function test results
rustc e03_control_flow.rs && ./e03_control_flow  # Should print: control flow demos
rustc e04_types.rs && ./e04_types  # Should print: type operation results
rustc e05_fizzbuzz.rs && ./e05_fizzbuzz  # Should print: FizzBuzz 1-15, 1-20
```

## Common Issues

| Issue | Cause | Solution |
|-------|-------|----------|
| `error[E0308]: mismatched types` | Type annotation doesn't match value | Check the type annotation vs the actual value |
| `error[E0384]: cannot assign twice to immutable variable` | Missing `mut` keyword | Add `mut` to the variable declaration |
| `error[E0425]: cannot find value in this scope` | Variable is out of scope | Check the `{}` blocks where the variable is defined |
| `error: expected expression, found keyword` | Syntax error | Check for missing semicolons or parentheses |

## Moving Forward

After completing this module:

- **Module 02:** Ownership, References, and Borrowing
- **Module 03:** Structs and Pattern Matching
- **Module 04:** Error Handling
- **Module 05:** Collections and Iterators

## Tips for Success

1. **Code along:** Don't just read the examples, type them yourself!
2. **Embrace the compiler:** Error messages are guidance, not punishment
3. **Experiment:** Change values, tweak functions, see what breaks
4. **Compare to Python:** The Python ↔ Rust comparisons are intentional
5. **Practice regularly:** 30 minutes daily is better than 4 hours once a week

## Quick Reference

### Installation & Basics

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Create a new project
cargo new my_project
cd my_project

# Compile a single file
rustc my_file.rs

# Run tests
cargo test

# Build for release
cargo build --release
```

### Syntax Cheat Sheet

```rust
// Variables
let x = 5;           // Immutable
let mut y = 5;       // Mutable
const PI: f64 = 3.14159;  // Constant

// Functions
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Control flow
if x > 0 { "pos" } else { "non-pos" }
for i in 0..10 { println!("{}", i); }
while x > 0 { x -= 1; }
loop { break; }

// Types
let n: i32 = 42;
let f: f64 = 3.14;
let b: bool = true;
let ch: char = 'a';
let s: &str = "hello";
let t: String = String::from("world");

// Collections
let arr = [1, 2, 3];
let vec = vec![1, 2, 3];
```

Good luck, and happy learning!
