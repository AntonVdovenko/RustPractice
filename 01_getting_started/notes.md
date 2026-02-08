# Module 01: Getting Started with Rust

A comprehensive guide for Python developers learning Rust.

---

## Table of Contents

1. [Installing Rust](#installing-rust)
2. [Hello World: Anatomy of a Rust Program](#hello-world-anatomy)
3. [Variables and Mutability](#variables-and-mutability)
4. [Data Types](#data-types)
5. [Type Inference vs Explicit Annotation](#type-inference)
6. [Constants vs Variables](#constants-vs-variables)
7. [Functions](#functions)
8. [Control Flow](#control-flow)
9. [Shadowing](#shadowing)
10. [Comments](#comments)

---

## Installing Rust

### The Rust Toolchain

Rust comes with three main tools:

1. **rustc** — The Rust compiler (like `python` interpreter)
2. **cargo** — The package manager and build system (like `pip` + `make`)
3. **rustup** — The toolchain installer and manager (like `conda` or `pyenv`)

### Installation Steps

**On Linux/macOS:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

**On Windows:**
Download and run the installer from https://rustup.rs/

### Verify Installation

```bash
rustc --version
cargo --version
rustup --version
```

### Key Tools You'll Use

| Tool | Purpose | Python Equivalent |
|------|---------|-------------------|
| `rustc` | Compiler | `python -m py_compile` |
| `cargo` | Build system | `setuptools` + `pip` + `make` |
| `rustup` | Toolchain manager | `conda` or `pyenv` |

**Create and run your first project:**
```bash
cargo new my_project
cd my_project
cargo run
```

Cargo automatically creates:
- `Cargo.toml` — Project manifest (like `pyproject.toml`)
- `src/main.rs` — Entry point for executables
- `src/lib.rs` — Entry point for libraries

---

## Hello World: Anatomy of a Rust Program

### Python Version
```python
def main():
    print("Hello, world!")

if __name__ == "__main__":
    main()
```

### Rust Version
```rust
fn main() {
    println!("Hello, world!");
}
```

### Breaking It Down

| Rust | Explanation |
|------|-------------|
| `fn main() {` | Define a function named `main`. `fn` is the keyword (not `def` like Python). The `main` function is the program's entry point. |
| `println!` | A **macro** (not a function!) that prints to stdout with a newline. The `!` suffix indicates it's a macro. |
| `"Hello, world!"` | String literal. In Rust, `"..."` is a `&str` (string slice), not a dynamic string. |
| `;` | **Semicolons are important!** They end statements. Without a semicolon, the last expression is the return value. |
| `}` | Close the function scope. |

### Key Differences from Python

| Feature | Python | Rust |
|---------|--------|------|
| **Entry point** | `if __name__ == "__main__"` | `fn main() {}` |
| **Print function** | `print()` — regular function | `println!()` — macro (note the `!`) |
| **Indentation** | Mandatory (defines scope) | Optional (braces `{}` define scope) |
| **Semicolons** | Never used | Always used (with nuances) |
| **String literals** | `str` is mutable; `"text"` is a string | `"text"` is `&str` (immutable slice); `String` is mutable |

### The Semicolon Rule

**The semicolon converts an expression into a statement:**

```rust
// Expression: no semicolon
fn add(a: i32, b: i32) -> i32 {
    a + b  // This is returned
}

// Statement: with semicolon
fn add_but_return_nothing(a: i32, b: i32) {
    let _ = a + b;  // The value is discarded, nothing is returned
}
```

**Python equivalent:**
```python
def add(a, b):
    return a + b  # Explicit return

def add_with_print(a, b):
    print(a + b)  # Statement; function returns None
```

---

## Variables and Mutability

### Python: Everything is (relatively) Mutable

```python
x = 5
x = 10  # Reassignment is trivial

my_list = [1, 2, 3]
my_list.append(4)  # Mutation is the default

my_dict = {"key": "value"}
my_dict["key"] = "new_value"  # Mutation is encouraged
```

In Python, you mutate first and ask questions later.

### Rust: Explicit Mutability

```rust
let x = 5;
x = 10;  // ❌ Error: cannot assign twice to immutable variable

let mut y = 5;
y = 10;  // ✅ OK: y is mutable
```

**Comparison Table:**

| Concept | Python | Rust |
|---------|--------|------|
| Default mutability | Mutable | Immutable |
| Declare a variable | `x = 5` | `let x = 5;` |
| Make it mutable | N/A (all mutable) | `let mut x = 5;` |
| Reassign a variable | `x = 10` | `x = 10;` (if `mut`) |
| Type annotation | Optional | Often inferred, can be explicit |

### Why This Matters

**Rust's immutability by default is a safety feature:**

- **Python ML code (potential bug):**
  ```python
  def process_data(data):
      data[0] = 999  # Oops! Modified the original list
      return data

  my_list = [1, 2, 3]
  result = process_data(my_list)
  print(my_list)  # [999, 2, 3] — Original was mutated!
  ```

- **Rust forces you to be explicit:**
  ```rust
  fn process_data(data: &mut Vec<i32>) {
      data[0] = 999;  // Clear: this mutates the original
  }

  let mut my_vec = vec![1, 2, 3];
  process_data(&mut my_vec);  // Clear: I'm allowing mutation
  println!("{:?}", my_vec);  // [999, 2, 3]
  ```

### Variable Binding Examples

```rust
// Immutable variable
let name = "Alice";
// name = "Bob";  // ❌ Error

// Mutable variable
let mut age = 25;
age = 26;  // ✅ OK

// Type annotation (explicit)
let count: i32 = 42;
let mut balance: f64 = 100.50;
```

---

## Data Types

### Overview

| Category | Rust Types | Python Equivalent |
|----------|-----------|-------------------|
| **Integers** | `i8`, `i16`, `i32`, `i64`, `i128`, `isize`, `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | `int` (arbitrary precision) |
| **Floats** | `f32`, `f64` | `float` |
| **Boolean** | `bool` | `bool` |
| **Character** | `char` | `str` (single character) |
| **String** | `String`, `&str` | `str` |
| **Collections** | `Vec`, `[T; n]`, `HashMap` | `list`, `tuple`, `dict` |

### Integers

**Signed vs Unsigned:**

```rust
let x: i32 = -5;      // Signed: can be negative
let y: u32 = 5;       // Unsigned: always non-negative
```

**Size variants:**

```rust
let a: i8 = 127;      // -128 to 127
let b: u8 = 255;      // 0 to 255
let c: i32 = 2_147_483_647;  // Underscores for readability
let d: i64 = 9_223_372_036_854_775_807;
let e: isize = 42;    // Platform-dependent (32/64 bit)
let f: usize = 42;    // Platform-dependent (32/64 bit)
```

**Default integer type is `i32`:**

```rust
let num = 42;  // Type: i32
```

### Floats

```rust
let pi: f64 = 3.14159;     // Double precision (default)
let e: f32 = 2.71828;      // Single precision
let also_f64 = 2.0;        // Explicit float literal
let also_f64_2 = 2.;       // Trailing dot
```

**Key differences from Python:**

| Python | Rust |
|--------|------|
| `3 / 2` = `1.5` (true division) | `3 / 2` = `1` (integer division) |
| `3 // 2` = `1` (floor division) | `3.0 / 2.0` = `1.5` (float division) |
| Division never panics | Division by zero panics in debug, wraps in release |

```rust
let result = 5 / 2;      // 2 (integer division)
let result = 5.0 / 2.0;  // 2.5 (float division)
```

### Booleans

```rust
let is_active = true;
let is_finished: bool = false;

// Often used in control flow
if is_active {
    println!("Active!");
}
```

### Characters

```rust
let letter = 'a';
let emoji = '😀';
let space = ' ';

// Note: char must be a SINGLE character
// let multi = 'abc';  // ❌ Error
```

### Strings: `&str` vs `String`

This is crucial for Rust beginners!

#### `&str` — String Slice (Immutable Reference)

```rust
let greeting = "Hello";  // Type: &str

// String literals are &str
let message: &str = "This is a string slice";

// Immutable by default
// greeting.push('!');  // ❌ Error: &str doesn't have push
```

**Python equivalent:** Built-in `str` type

```python
greeting = "Hello"
# Python str is immutable too, but you don't usually think about it
```

#### `String` — Owned String (Mutable)

```rust
let mut message = String::from("Hello");
message.push_str(" world");  // ✅ OK
println!("{}", message);     // "Hello world"

// Convenient macro for creating strings
let mut greeting = "Hi".to_string();
greeting.push('!');
println!("{}", greeting);  // "Hi!"
```

**Python equivalent:** Regular `str` operations

```python
message = "Hello"
message = message + " world"  # "Hello world"
# In Python, strings are immutable, but reassignment makes it feel mutable
```

#### Side-by-Side Comparison

```rust
// Rust
let s1: &str = "Hello";        // Immutable slice
let mut s2 = String::from("Hello");  // Owned, mutable
s2.push_str(" world");         // Mutate s2
println!("{}", s1);            // Borrow s1
println!("{}", s2);            // Move s2 (ownership)
```

```python
# Python
s1 = "Hello"                   # Immutable string
s2 = "Hello"                   # Immutable string
s2 = s2 + " world"             # Create new string
print(s1)                      # "Hello"
print(s2)                      # "Hello world"
```

### Arrays and Vectors

#### Fixed-size Arrays (Stack)

```rust
let arr = [1, 2, 3, 4, 5];           // Type: [i32; 5]
let arr: [i32; 5] = [1, 2, 3, 4, 5]; // Explicit type
let arr = [0; 5];                     // [0, 0, 0, 0, 0]

println!("{}", arr[0]);  // 0-indexed
```

#### Vectors (Dynamic, Heap-allocated)

```rust
let mut vec = vec![1, 2, 3, 4, 5];  // Macro to create vector
vec.push(6);                         // Append element
vec.pop();                           // Remove last element

for num in &vec {
    println!("{}", num);
}
```

**Python equivalent:**

```python
# Array (fixed size) - use tuple
arr = (1, 2, 3, 4, 5)

# Vector (dynamic) - use list
vec = [1, 2, 3, 4, 5]
vec.append(6)
vec.pop()

for num in vec:
    print(num)
```

---

## Type Inference vs Explicit Annotation

### Rust Infers Types from Context

```rust
let x = 5;           // Type inferred: i32
let y = 5.0;         // Type inferred: f64
let z = vec![1, 2];  // Type inferred: Vec<i32>
```

### When You Need Explicit Annotation

```rust
// Ambiguous: could be i32, i64, etc.
let num: i64 = 5;

// Needed for empty collections
let mut nums: Vec<i32> = Vec::new();

// Function parameters always need types
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### Python Comparison

```python
# Python (runtime, optional type hints)
x = 5  # Type is int at runtime

# Type hints (optional, for static checkers like mypy)
x: int = 5
nums: List[int] = []

def add(a: int, b: int) -> int:
    return a + b
```

**Key difference:** Python type hints are optional and not enforced at runtime. Rust types are mandatory and checked at compile time.

---

## Constants vs Variables

### Variables (with `let`)

```rust
let x = 5;           // Immutable by default
let mut y = 5;       // Explicitly mutable
```

Variables have **block scope** (like Python's function scope):

```rust
{
    let x = 5;
    println!("{}", x);  // ✅ OK: 5
}
// println!("{}", x);  // ❌ Error: x is out of scope
```

### Constants (with `const`)

```rust
const PI: f64 = 3.14159;
const MAX_PLAYERS: u32 = 4;

// Constants are ALWAYS immutable
// const SCORE: u32;  // ❌ Error: must be initialized
// const mut X: i32 = 5;  // ❌ Error: can't use mut with const
```

**Key differences:**

| Feature | `let` | `const` |
|---------|-------|--------|
| **Mutability** | Can be `mut` | Always immutable |
| **Type annotation** | Optional (inferred) | **Required** |
| **Initialization** | At declaration | Must be constant expression |
| **Scope** | Block scope | Global or module scope |
| **Performance** | Variable (stack/heap) | Optimized away at compile time |

### Python Comparison

```python
# Python has no constants—just conventions
CONSTANT = 5  # By convention, ALL_CAPS means "don't change me"
x = 5

# Python has no compile-time constants
# The best practice is to use module-level variables
```

---

## Functions

### Basic Syntax

```rust
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    let greeting = greet("Alice");
    println!("{}", greeting);
}
```

### Parameters

Rust requires explicit types for all parameters:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn subtract(x: f64, y: f64) -> f64 {
    x - y
}

fn describe(name: &str, age: u32) -> String {
    format!("{} is {} years old", name, age)
}
```

**Python equivalent:**

```python
def add(a: int, b: int) -> int:
    return a + b

def describe(name: str, age: int) -> str:
    return f"{name} is {age} years old"
```

### Return Values

**Implicit return (expression without semicolon):**

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon! This is the return value
}

fn main() {
    println!("{}", add(2, 3));  // 5
}
```

**Explicit return (rare, with `return` keyword):**

```rust
fn add_verbose(a: i32, b: i32) -> i32 {
    return a + b;  // Early return
}
```

**No return value:**

```rust
fn print_number(n: i32) {
    // No -> return type specified
    println!("{}", n);
}

fn main() {
    print_number(5);  // Side effect only
}
```

### The Semicolon Rule Again

```rust
// Returns i32
fn returns_five() -> i32 {
    5  // Expression
}

// Returns () — the "unit" type (like Python's None)
fn returns_nothing() {
    5;  // Statement (semicolon discards value)
}

// Also returns () — implicit
fn also_returns_nothing() {
}
```

### Multi-statement Functions

```rust
fn process(x: i32) -> i32 {
    let doubled = x * 2;      // Statement
    let squared = doubled * doubled;  // Statement
    squared                    // Expression: return value
}

fn main() {
    println!("{}", process(5));  // 100
}
```

### Python Comparison

```python
def add(a: int, b: int) -> int:
    return a + b

def process(x: int) -> int:
    doubled = x * 2
    squared = doubled * doubled
    return squared
```

---

## Control Flow

### `if` Expressions (Not Just Statements!)

In Rust, `if` is an **expression**, meaning it returns a value:

```rust
let number = 5;
if number > 0 {
    println!("Positive");
} else if number < 0 {
    println!("Negative");
} else {
    println!("Zero");
}
```

**Using `if` as an expression:**

```rust
let number = 5;
let message = if number > 0 {
    "positive"
} else {
    "non-positive"
};
println!("{}", message);  // "positive"
```

**Important:** Both branches must return the same type!

```rust
let number = 5;
let result = if number > 0 {
    5
} else {
    "five"  // ❌ Error: mismatched types
};
```

**Python equivalent:**

```python
number = 5
message = "positive" if number > 0 else "non-positive"
print(message)
```

### Loops

#### `loop` — Infinite Loop

```rust
let mut counter = 0;
loop {
    counter += 1;
    println!("{}", counter);

    if counter == 5 {
        break;  // Exit the loop
    }
}
```

**Python equivalent:**

```python
counter = 0
while True:
    counter += 1
    print(counter)

    if counter == 5:
        break
```

#### `while` — Conditional Loop

```rust
let mut number = 5;
while number > 0 {
    println!("{}", number);
    number -= 1;
}
```

**Python equivalent:**

```python
number = 5
while number > 0:
    print(number)
    number -= 1
```

#### `for` — Iterator Loop with Ranges

```rust
// Iterate 0 to 4
for i in 0..5 {
    println!("{}", i);
}

// Inclusive range 0 to 5
for i in 0..=5 {
    println!("{}", i);
}

// Iterate over a collection
let arr = [1, 2, 3, 4, 5];
for item in &arr {
    println!("{}", item);
}

// Iterate with ownership
let vec = vec![1, 2, 3];
for item in vec {
    println!("{}", item);
}
```

**Python equivalent:**

```python
# Iterate 0 to 4
for i in range(5):
    print(i)

# Inclusive range 0 to 5
for i in range(6):
    print(i)

# Iterate over a collection
arr = [1, 2, 3, 4, 5]
for item in arr:
    print(item)
```

### Ranges

Ranges are **lazy iterators** in Rust:

```rust
// Exclusive range
let range1 = 0..5;     // 0, 1, 2, 3, 4 (not 5)

// Inclusive range
let range2 = 0..=5;    // 0, 1, 2, 3, 4, 5

// Use in loops
for i in 1..10 {
    println!("{}", i);
}
```

### `match` — Pattern Matching

```rust
let number = 5;

match number {
    1 => println!("One"),
    2 => println!("Two"),
    3 | 4 => println!("Three or Four"),
    5..=10 => println!("Five to Ten"),
    _ => println!("Other"),  // Catch-all
}
```

**Python equivalent (closest):**

```python
number = 5

match number:  # Python 3.10+
    case 1:
        print("One")
    case 2:
        print("Two")
    case 3 | 4:
        print("Three or Four")
    case 5 | 6 | 7 | 8 | 9 | 10:
        print("Five to Ten")
    case _:
        print("Other")
```

---

## Shadowing

Shadowing is when you declare a new variable with the same name, effectively "hiding" the previous one:

```rust
let x = 5;
println!("{}", x);  // 5

let x = x + 1;      // Shadowing: new binding
println!("{}", x);  // 6

let x = "text";     // Shadowing with different type
println!("{}", x);  // "text"
```

**Key point:** Shadowing creates a new binding, not reassignment:

```rust
let x = 5;
// x = x + 1;  // ❌ Error: can't reassign immutable variable
let x = x + 1;  // ✅ OK: shadowing creates new binding
```

### Why Shadowing?

Shadowing is useful for transformations:

```rust
let x_str = "5";
let x: i32 = x_str.parse().unwrap();  // Transform string to int
println!("{}", x);  // 5 (integer)

// Instead of creating a new variable like x_int
```

**Python equivalent (conceptually):**

```python
x = "5"
x = int(x)  # Reassignment (not shadowing per se)
print(x)  # 5
```

---

## Comments

### Single-line Comments

```rust
// This is a single-line comment
let x = 5;  // End-of-line comment
```

### Multi-line Comments

```rust
/*
This is a multi-line comment.
It can span multiple lines.
*/
```

### Documentation Comments

```rust
/// This is a documentation comment.
/// It documents the function below.
/// You can use markdown here.
///
/// # Examples
///
/// ```
/// add(2, 3);
/// ```
fn add(a: i32, b: i32) -> i32 {
    a + b
}

//! This is an inner documentation comment.
//! It documents the enclosing module/file.
```

---

## Quick Reference: Python ↔ Rust Translations

### Variables

| Python | Rust |
|--------|------|
| `x = 5` | `let x = 5;` |
| `x = 10` (reassign) | `let mut x = 5; x = 10;` |
| `CONSTANT = 5` (convention) | `const CONSTANT: i32 = 5;` |

### Functions

| Python | Rust |
|--------|------|
| `def add(a, b):` | `fn add(a: i32, b: i32) -> i32 {` |
| `return a + b` | `a + b` (or `return a + b;`) |
| `def greet(name):` | `fn greet(name: &str) {` |

### Control Flow

| Python | Rust |
|--------|------|
| `if x > 0:` | `if x > 0 {` |
| `elif x < 0:` | `} else if x < 0 {` |
| `else:` | `} else {` |
| `while x > 0:` | `while x > 0 {` |
| `for i in range(5):` | `for i in 0..5 {` |
| `for item in list:` | `for item in &list {` |

### Strings

| Python | Rust |
|--------|------|
| `"hello"` | `"hello"` (type: `&str`) |
| `name = "Alice"` | `let name = "Alice";` (type: `&str`) |
| `msg = f"Hi {name}"` | `format!("Hi {}", name)` (type: `String`) |
| `msg = "Hi " + name` | `let msg = format!("Hi {}", name);` |

### Collections

| Python | Rust |
|--------|------|
| `arr = [1, 2, 3]` | `let arr = [1, 2, 3];` (fixed size) |
| `list = [1, 2, 3]` | `let mut vec = vec![1, 2, 3];` (dynamic) |
| `list.append(4)` | `vec.push(4);` |
| `len(list)` | `vec.len()` |

---

## Summary

You now understand:

1. **How to install and use Rust tools** (rustup, cargo, rustc)
2. **Basic program structure** with `fn main() {}`
3. **Variables with explicit mutability** (`let` vs `let mut`)
4. **Rust's type system** (integers, floats, booleans, strings, characters)
5. **How types are inferred** but can be explicit
6. **Constants** with `const` and their differences from variables
7. **Function syntax** with explicit parameter types and return types
8. **Control flow** (if/else expressions, loops, match)
9. **Shadowing** as a way to rebind variables with new types
10. **Comments and documentation**

The key theme: **Rust is explicit about ownership, mutability, and types to prevent bugs at compile time.**

---

## What's Next?

In Module 02, you'll learn about:

- **Ownership and Borrowing** — Rust's memory safety system
- **References** (`&T` and `&mut T`)
- **Lifetimes** — How long data lives
- **Structs and Enums** — Custom data types
- **Pattern Matching** — Advanced use of `match`

Keep practicing the exercises!
