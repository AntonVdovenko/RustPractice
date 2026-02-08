# Module 02: Ownership and Borrowing

## Overview

This is the most important module in your Rust journey. Ownership is **the concept that makes Rust unique** and represents the biggest mental shift from Python.

In Python, you never think about ownership—the garbage collector handles memory automatically. In Rust, **you are responsible for thinking about ownership**, and the compiler enforces your design at compile time. This gives Rust three superpowers:

1. **Memory safety without a garbage collector** — No GC pauses, predictable performance
2. **Zero-cost abstractions** — Borrowing and referencing have zero runtime overhead
3. **Guaranteed thread safety** — The ownership system prevents data races at compile time

This module is structured to guide you from basic concepts to practical patterns that professional developers use.

---

## Learning Structure

### 1. **notes.md** — Comprehensive Theory

Start here! This document covers:

- **Stack vs Heap** — Why this matters in Rust (unlike Python)
- **The Three Ownership Rules** — The foundation of everything
- **Move Semantics** — How assignment works in Rust vs Python
- **Copy vs Clone** — When data is duplicated vs moved
- **References & Borrowing** — How to lend data without losing ownership
- **The Borrowing Rules** — The compiler's rules for safe lending
- **Dangling References** — Why Rust prevents them (and Python doesn't need to)
- **Slices** — Zero-cost references to parts of collections
- **String Deep Dive** — String vs &str, the #1 confusion point
- **Mental Models** — How to think like a Rust programmer
- **Common Patterns** — Real-world ownership patterns

**Read this first.** It's detailed and uses Python comparisons throughout to help you understand the differences.

---

### 2. **exercises/** — Practice Problems

Five progressive exercises that build on each other:

#### **e01_ownership.rs** — Learn Ownership
Exercises that teach:
- How ownership moves when you assign values
- Why moved values become invalid
- How functions consume ownership
- When ownership returns from functions
- Copy types vs non-Copy types

**Start here** if you're new to ownership.

#### **e02_references.rs** — Master Borrowing
Exercises that teach:
- Immutable references (&T)
- Mutable references (&mut T)
- The borrowing rules (one mutable OR many immutable)
- How borrows end when they're done being used
- Returning references safely

**Do this** once ownership clicks.

#### **e03_slices.rs** — Use Slices Effectively
Exercises that teach:
- String slices (&str)
- Vector/Array slices (&[T])
- Why slices are more flexible than owned collections
- Function signatures using slices
- Mutable slices

**Do this** to understand the power of slices.

#### **e04_strings.rs** — Master String Types
Exercises that teach:
- String vs &str distinction
- String creation and conversion
- Function parameters (why &str, not String)
- String concatenation (the right way)
- Common string patterns

**Do this** because String/&str confusion is the #1 beginner issue.

#### **e05_ownership_challenge.rs** — Integrate All Concepts
A comprehensive challenge combining:
- Struct definitions with owned data
- Methods using &self, &mut self, and self
- Returning owned and borrowed data
- Real-world patterns like data pipelines

**Do this** to solidify everything.

---

### 3. **solutions/** — Working Code with Explanations

Each exercise has a corresponding solution file:

- **s01_ownership.rs** — Fixed code + detailed explanations
- **s02_references.rs** — Fixed code + detailed explanations
- **s03_slices.rs** — Fixed code + detailed explanations
- **s04_strings.rs** — Fixed code + detailed explanations
- **s05_ownership_challenge.rs** — Complete implementation + comments

**Important:** The solutions aren't just correct code—each one includes **WHY the fix works** with ownership explanations.

All solutions compile with:
```bash
rustc filename.rs && ./filename
```

---

## How to Use This Module

### Recommended Learning Path

1. **Read notes.md completely** (60-90 minutes)
   - Get the mental models down
   - Pay attention to Python comparisons
   - Don't worry if you don't understand everything yet

2. **Work through exercises in order:**
   - Read exercise file
   - Try to fix the code yourself
   - Look at solution when stuck
   - **Read the explanation comments** — this is where the learning happens
   - Run the solution code to see it work

3. **Focus on understanding, not completion:**
   - Each exercise teaches one concept
   - Make sure you understand WHY each fix works
   - Don't just copy-paste solutions

### Timing

- **e01_ownership.rs**: 30-45 minutes (this is the hardest concept)
- **e02_references.rs**: 30-40 minutes (easier once ownership clicks)
- **e03_slices.rs**: 25-35 minutes (practical application)
- **e04_strings.rs**: 25-35 minutes (very practical)
- **e05_ownership_challenge.rs**: 45-60 minutes (synthesis)

**Total: 2.5-4 hours**

This is the most important investment you'll make in learning Rust. Once this module clicks, everything else becomes easier.

---

## Key Concepts Summary

### The Three Ownership Rules

```rust
// Rule 1: Each value has one owner
let s = String::from("hello");
println!("{}", s);  // s owns the string

// Rule 2: When owner goes out of scope, value is dropped
{
    let s = String::from("temporary");
}  // s is dropped here, memory freed

// Rule 3: Ownership can be transferred (moved)
let s1 = String::from("hello");
let s2 = s1;  // Ownership moves to s2
// s1 is now invalid
println!("{}", s2);  // OK
```

### Move vs Copy

```rust
// Stack types are COPIED on assignment
let x = 5;
let y = x;
println!("{}, {}", x, y);  // Both valid! (i32 is Copy)

// Heap types are MOVED on assignment
let s1 = String::from("hello");
let s2 = s1;
// println!("{}", s1);  // ERROR: s1 is invalid (moved to s2)
println!("{}", s2);  // OK
```

### Borrowing with References

```rust
// Immutable borrow (&T)
let s = String::from("hello");
let r = &s;  // Borrow s
println!("{}, {}", s, r);  // Both valid, read-only

// Mutable borrow (&mut T)
let mut s = String::from("hello");
let r = &mut s;  // Mutable borrow
r.push_str(" world");
println!("{}", s);  // Modified in place
```

### The Borrowing Rules

```rust
// You can have multiple immutable references
let s = String::from("hello");
let r1 = &s;
let r2 = &s;
let r3 = &s;
println!("{}, {}, {}", r1, r2, r3);  // OK

// OR one mutable reference
let mut s = String::from("hello");
let r = &mut s;
r.push_str(" world");
// println!("{}, {}, {}", s, r, r);  // NO: can't mix mutable and immutable

// But NOT both at the same time
let mut s = String::from("hello");
let imm = &s;
// let mut_ref = &mut s;  // ERROR: can't have mutable with immutable active
```

### String vs &str

```rust
// String: owns heap-allocated data
let s: String = String::from("hello");  // Allocates on heap
let mut_s: &mut String;  // Can be mutable
// Can modify: s.push_str(" world");

// &str: borrows string data
let r: &str = "hello";  // String literal (&'static str)
let r: &str = &s;  // Borrow from String (coerces automatically)
let r: &str = &s[0..5];  // Slice of String

// Function signature tip:
// Bad: fn process(s: String)  // Takes ownership, limiting
// Good: fn process(s: &str)  // Borrows, flexible
```

### Slices: Zero-Cost References

```rust
// String slice
let s = String::from("hello world");
let word = &s[0..5];  // type: &str, borrows from s
println!("{}", word);  // "hello"
println!("{}", s);  // s still valid!

// Array/Vector slice
let v = vec![1, 2, 3, 4, 5];
let slice = &v[1..4];  // type: &[i32], borrows from v
println!("{:?}", slice);  // [2, 3, 4]
println!("{:?}", v);  // v still valid!

// Slices in function signatures are powerful
fn process(items: &[i32]) -> i32 {  // Works with Vec, arrays, slices
    items.iter().sum()
}

process(&v);           // Pass vector
process(&[1, 2, 3]);   // Pass array literal
process(&v[1..3]);     // Pass slice of vector
```

---

## Common Mistakes to Watch For

### Mistake 1: Using After Move
```rust
let s = String::from("hello");
let s2 = s;
println!("{}", s);  // ERROR: s was moved
```
**Fix:** Use references instead of moving
```rust
let s = String::from("hello");
println!("{}", s);  // Borrow, don't move
```

### Mistake 2: Multiple Mutable References
```rust
let mut s = String::from("hello");
let r1 = &mut s;
let r2 = &mut s;  // ERROR: can't have two mutable borrows
```
**Fix:** Use one at a time
```rust
let mut s = String::from("hello");
let r1 = &mut s;
r1.push_str(" world");
// r1 is done being used here
let r2 = &mut s;  // OK now!
r2.push_str("!");
```

### Mistake 3: Mixing Mutable and Immutable
```rust
let mut s = String::from("hello");
let r = &s;
let m = &mut s;  // ERROR: can't have both active
```
**Fix:** Immutable references must be done
```rust
let mut s = String::from("hello");
let r = &s;
println!("{}", r);  // r is done being used
let m = &mut s;  // OK now!
m.push_str(" world");
```

### Mistake 4: String vs &str Confusion
```rust
fn process(s: String) -> String {  // Takes ownership, inflexible
    s.to_uppercase()
}
```
**Fix:** Use &str for parameters
```rust
fn process(s: &str) -> String {  // Borrows, flexible
    s.to_uppercase()
}
```

---

## Mindset Shift

### Python Way
"Everything is an object with a reference. The garbage collector will clean up eventually."

### Rust Way
"I need to decide: do I need to OWN this value, or just BORROW it?"

This single question guides most Rust code:

- **Own it** (`let x = value`) when: you're creating it, you need to modify it long-term, you're returning it
- **Borrow it** (`let x = &value`) when: you just need to read it, you pass it to functions, multiple parts of code need it

---

## After This Module

Once ownership is solid, you're ready for:

1. **Lifetimes** — Explicit lifetime annotations for complex borrowing scenarios
2. **Smart Pointers** — Box, Rc, RefCell for advanced ownership patterns
3. **Traits** — Polymorphism built on top of ownership
4. **Generics** — Writing code that works with many types, respecting ownership

But ownership is the hardest part. Once this clicks, Rust becomes enjoyable.

---

## Testing Your Solutions

When Rust is installed, test solutions with:

```bash
# Compile and run
rustc solutions/e01_ownership.rs && ./e01_ownership

# Or test with cargo
cargo run --example e01_ownership
```

All solutions are designed to compile without errors or warnings.

---

## Tips for Success

1. **Lean on the compiler** — It's not being mean, it's preventing bugs
2. **Read error messages carefully** — They're incredibly helpful and specific
3. **Use the playground** — https://play.rust-lang.org/ to experiment quickly
4. **Think ownership first** — Before writing code, ask "who owns what?"
5. **Borrow by default** — Only take ownership when necessary
6. **Use &str not &String** — More flexible for function parameters
7. **Use slices not collections** — More flexible for function parameters
8. **Understand the borrow ends** — When last used, not at end of scope
9. **Don't fight the compiler** — If it won't compile, there's usually a safety reason
10. **Be patient** — This takes time, but it's worth learning right

---

## Quick Reference

| Type | What | Example |
|------|------|---------|
| `String` | Owns heap data | `String::from("hello")` |
| `&String` | Borrows String | `&owned_string` |
| `&str` | Borrows string data | `&s[..5]` or `"literal"` |
| `Vec<T>` | Owns heap array | `vec![1, 2, 3]` |
| `&[T]` | Borrows array | `&vec[1..3]` |
| `i32` | Stack data | `42` |
| `&i32` | Borrows stack data | `&x` |

| Pattern | Meaning | Example |
|---------|---------|---------|
| `let x = value` | Move/copy into x | `let s = s1;` |
| `let x = &value` | Immutable borrow | `let r = &s;` |
| `let x = &mut value` | Mutable borrow | `let r = &mut s;` |
| `fn f(x: T)` | Takes ownership | `fn process(s: String)` |
| `fn f(x: &T)` | Borrows immutably | `fn process(s: &str)` |
| `fn f(x: &mut T)` | Borrows mutably | `fn append(s: &mut String)` |

---

## You've Got This!

Ownership is hard, but it's the key to understanding Rust. Every error you encounter is the compiler preventing a bug. Every frustration is you learning how to write safer, faster code.

Take your time with this module. Once it clicks, you'll understand why Rust is worth the effort.

**Go forth and own your code! 🦀**
