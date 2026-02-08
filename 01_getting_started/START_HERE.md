# START HERE: Rust Module 01 Learning Guide

## Welcome, Python Developer! 👋

You're about to learn Rust. This module is designed specifically for Python engineers—we'll compare everything to what you already know.

### Quick Navigation

1. **Just want to start?** → Go straight to "How to Learn"
2. **Want an overview?** → Read "What You'll Learn"
3. **Need to install Rust first?** → See "Before You Start"
4. **Have limited time?** → Check "Quick Start (2 Hours)"

---

## Before You Start

### Install Rust

```bash
# If you haven't installed Rust yet:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Verify:
rustc --version
cargo --version
```

**Takes ~5 minutes.**

### Verify This Module Works

```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started

# Try compiling a solution file
rustc solutions/e01_variables.rs && ./e01_variables

# You should see output like:
# x = 6
# y = 15
# ...
```

If that works, you're ready to go! 🚀

---

## What You'll Learn

### By the End of This Module

**You will understand:**
- How Rust differs from Python (immutability, types, memory)
- Basic Rust syntax (variables, functions, loops)
- How to read Rust compiler errors
- When to use `let`, `let mut`, and `const`
- The difference between `&str` and `String`
- How to write functions with explicit types

**You will be able to:**
- Write simple Rust programs from scratch
- Read and understand Rust error messages
- Complete 5 progressively harder exercises
- Solve FizzBuzz in Rust
- Understand most beginner Rust code

**You will appreciate:**
- Why Rust enforces explicit mutability
- How compile-time type checking prevents bugs
- Why ownership matters (preview of Module 02)

### Topics Covered

| Topic | Pages | Time | Difficulty |
|-------|-------|------|-----------|
| Installation & Setup | Quick | 5 min | ⭐ |
| Hello World | 2 | 10 min | ⭐ |
| Variables & Mutability | 4 | 20 min | ⭐ |
| Data Types | 6 | 30 min | ⭐ |
| Type Annotations | 2 | 15 min | ⭐ |
| Constants | 2 | 10 min | ⭐ |
| Functions | 4 | 30 min | ⭐⭐ |
| Control Flow | 6 | 45 min | ⭐⭐ |
| Shadowing | 2 | 10 min | ⭐ |
| Comments | 1 | 5 min | ⭐ |

---

## How to Learn

### The Optimal Learning Path

```
Day 1 (3-4 hours):
├── Install Rust
├── Read: Hello World (notes.md)
├── Read: Variables & Mutability (notes.md)
├── Read: Data Types (notes.md)
└── Exercise: e01_variables.rs

Day 2 (2-3 hours):
├── Read: Functions (notes.md)
├── Exercise: e02_functions.rs
└── Review: Functions in your solution

Day 3 (2-3 hours):
├── Read: Control Flow (notes.md)
└── Exercise: e03_control_flow.rs

Day 4 (2-3 hours):
├── Read: Type Annotations & Casting (notes.md)
├── Exercise: e04_types.rs
└── Exercise: e05_fizzbuzz.rs

Day 5 (1-2 hours):
├── Extensions & review
└── Practice additional problems
```

### For Each Exercise

**Time: 45-90 minutes per exercise**

```
1. Read the TODO comments (5 min)
   └─ Understand what needs to be done

2. Try to implement (30-45 min)
   └─ Code without looking at solutions
   
3. Compile (5 min)
   └─ rustc exercises/eXX_topic.rs
   └─ Read error messages carefully!

4. Debug (15-30 min)
   └─ Fix compilation errors one by one
   └─ Google the error, check notes.md, or check QUICK_REFERENCE.md

5. Run (2 min)
   └─ ./eXX_topic
   └─ Verify output is correct

6. Review (5-10 min)
   └─ Compare to solutions/eXX_topic.rs
   └─ Understand any differences
```

---

## Quick Start (2 Hours)

**If you're in a hurry, follow this condensed version:**

### Hour 1: Read & Understand

```
(15 min) Read: "Hello World: Anatomy of a Rust Program" in notes.md
(15 min) Read: "Variables and Mutability" in notes.md
(15 min) Read: "Data Types" in notes.md
(15 min) Skim: "Functions" and "Control Flow" in notes.md
```

### Hour 2: Practice

```
(20 min) Exercise: e01_variables.rs
(20 min) Exercise: e02_functions.rs
(20 min) Exercise: e03_control_flow.rs
```

Then continue with e04 and e05 when you have more time.

---

## The 3 Most Important Concepts

### 1. Immutability by Default

**This is NOT Python!**

```rust
let x = 5;
x = 10;  // ERROR! Can't do this

let mut y = 5;
y = 10;  // OK, y is mutable
```

**Why?** Rust prevents accidental modifications that cause bugs.

**Remember:** Everything is immutable until you explicitly add `mut`.

### 2. Types Are Mandatory

**This is VERY different from Python!**

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Calling it correctly
add(2, 3)   // OK: 5

// Calling it wrong
add("2", 3)   // ERROR at compile time!
```

**Why?** Catch bugs before your code runs.

**Remember:** Every function parameter and return value needs a type.

### 3. Semicolons Control Returns

**This trips up every Python developer!**

```rust
// Returns 5
fn get_five() -> i32 {
    5  // No semicolon = return this value
}

// Returns nothing (type: ())
fn do_nothing() {
    5;  // Semicolon = discard value, don't return
}
```

**Why?** Rust treats the last expression as the return value.

**Remember:** Semicolon = statement (returns nothing), no semicolon = expression (returns value).

---

## Files to Know

### Must Read

| File | Purpose | Read When |
|------|---------|-----------|
| `notes.md` | Complete learning material | First, then reference |
| This file | Getting started guide | Now! (You are here) |

### Handy References

| File | Purpose | Use When |
|------|---------|----------|
| `QUICK_REFERENCE.md` | Syntax cheat sheet | Need a quick lookup |
| `README.md` | Module overview & tips | Want the big picture |

### Exercises & Solutions

| File | Your Job | When Done |
|------|----------|----------|
| `exercises/eXX_*.rs` | Complete/fix these | Check against solutions |
| `solutions/eXX_*.rs` | Reference answers | After you try first |

---

## Common Questions

### Q: What if I don't understand something?

**A:** Follow this sequence:
1. Read the relevant section in `notes.md`
2. Compare your code to the solution
3. Change one thing and recompile to see what happens
4. Break the problem into smaller pieces

### Q: What do I do when rustc gives an error?

**A:** READ THE ERROR! It tells you exactly what's wrong and often how to fix it.

```
error[E0308]: mismatched types
  --> exercises/e01_variables.rs:10:17
   |
10 | let count: i32 = "42";
   |            ---   ^^^^ expected `i32`, found `&str`
```

Translation: "You said the type is i32 but gave it a &str. Change "42" to 42."

### Q: I'm stuck on an exercise. Should I look at the solution?

**A:** 
1. Try for 15-20 minutes
2. Check the notes.md section on that topic
3. Try for another 10 minutes
4. Look at the solution (don't just copy, understand it)
5. Modify and experiment with the code

### Q: How long will this take?

**A:** 
- Reading: 2-3 hours
- Exercises: 5-8 hours
- Total: 8-12 hours (comfortably doable in a long weekend)

### Q: Do I need to memorize anything?

**A:**
- No! Use QUICK_REFERENCE.md
- Focus on understanding concepts
- Syntax you'll remember quickly

### Q: What should I do after this module?

**A:** 
- Read the "What's Next?" section in notes.md
- Start Module 02: Ownership and Borrowing
- (Not created yet, but you're ready for it!)

---

## Success Checklist

Before moving on, verify you can do these:

- [ ] **Install Rust** — `rustc --version` works
- [ ] **Understand let vs let mut** — Explain the difference
- [ ] **Know basic types** — i32, f64, bool, char, &str, String
- [ ] **Write functions** — With parameters and return types
- [ ] **Use loops** — for, while, loop
- [ ] **Understand semicolons** — When to use them for returns
- [ ] **Read compiler errors** — Use errors to guide fixes
- [ ] **Complete e01_variables** — Compiles and runs
- [ ] **Complete e02_functions** — Compiles and runs
- [ ] **Complete e03_control_flow** — Compiles and runs
- [ ] **Complete e04_types** — Compiles and runs
- [ ] **Complete e05_fizzbuzz** — Compiles and runs

If you can check all of these, you're ready for the next module!

---

## Pro Tips

### Tip 1: The Compiler Is Your Friend

Rust's compiler errors are **verbose but helpful**. They tell you:
- Exactly what's wrong
- Exactly where it is
- Often how to fix it

Don't be scared of errors—they're teaching you!

### Tip 2: Use the REPL for Quick Tests

```bash
# There's no built-in REPL, but you can make tiny files:
echo 'fn main() { println!("{}", 5 + 3); }' > test.rs
rustc test.rs && ./test
```

### Tip 3: Compare to Python Often

The notes.md has many side-by-side comparisons. Use them!

```python
# Python way
x = 5
```

```rust
// Rust way
let x = 5;
```

### Tip 4: Break Large Problems Into Small Ones

If you're stuck on e03, break it down:
1. Write the signature (gets function parameters right)
2. Add the loop
3. Add the if/else
4. Test each piece as you go

### Tip 5: Experiment

Try to break your code on purpose:
- Remove a `mut` and see what error you get
- Add a semicolon and see what happens
- Change a type annotation and try to compile

This teaches you how the compiler works!

---

## Get Started Now!

### Option A: Read First (Recommended)

```bash
# In your editor, open:
# /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/notes.md

# Read sections:
# 1. Hello World
# 2. Variables and Mutability
# 3. Data Types
```

### Option B: Learn by Doing (Impatient?)

```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started

# Look at an exercise
cat exercises/e01_variables.rs

# Try to fix it
# (You can do this even without reading notes.md)

# Compile and debug
rustc exercises/e01_variables.rs
```

Either way works. Pick one and start!

---

## Quick Syntax Reference

```rust
// Variables
let x = 5;              // Immutable
let mut y = 5;          // Mutable
y = 10;                 // OK

// Functions
fn add(a: i32, b: i32) -> i32 {
    a + b               // No semicolon = return value
}

// Control Flow
if x > 0 {
    "positive"
} else {
    "non-positive"
}

// Loops
for i in 0..5 { }       // 0, 1, 2, 3, 4
while x > 0 { x -= 1; }
loop { break; }

// Print
println!("Hello {}", name);

// Strings
let s: &str = "hello";              // Slice
let t: String = String::from("hi"); // Owned
let u = "text".to_string();         // Convert
```

See `QUICK_REFERENCE.md` for more.

---

## You're Ready! 🚀

Go ahead and:

1. **Read** one section of notes.md
2. **Try** an exercise
3. **Compile** and **debug**
4. **Celebrate** when it works!

The learning materials are comprehensive and well-organized. You've got everything you need.

Good luck! Feel free to revisit this file anytime you need a reference point.

---

**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/`

**Next:** Open `notes.md` and start with the "Hello World" section!
