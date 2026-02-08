# Rust Learning Curriculum for Python Engineers

Complete, self-paced learning modules for professionals transitioning from Python to Rust.

## Module Structure

### Module 01: Getting Started ✅ COMPLETE

**Status:** Ready to use
**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/`
**Duration:** 8-12 hours
**Level:** Beginner

#### What You'll Learn
- Rust syntax basics (variables, functions, control flow)
- Type system (compared to Python's dynamic typing)
- How to read compiler errors
- String operations (&str vs String)
- Functions with explicit types
- FizzBuzz implementation

#### What's Included
- **Detailed notes** (980 lines) with Python↔Rust comparisons
- **5 progressive exercises** (e01-e05) with increasing difficulty
- **5 reference solutions** (with extensions for advanced learners)
- **Multiple guides** (START_HERE, README, Quick Reference)
- **43+ Python code examples** for comparison

#### How to Start
```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/
cat START_HERE.md
```

---

## Module 01 Contents

### Documentation Files

| File | Purpose | Size |
|------|---------|------|
| **START_HERE.md** | Entry point and navigation | 11KB |
| **notes.md** | Comprehensive learning material | 20KB |
| **README.md** | Module overview and guidance | 8.5KB |
| **QUICK_REFERENCE.md** | Syntax cheat sheet | 6.9KB |
| **FILE_MANIFEST.txt** | Complete file descriptions | 13KB |

### Exercise Files (Your Work)

| File | Topic | Difficulty | Time |
|------|-------|-----------|------|
| e01_variables.rs | Variables & Mutability | ⭐ | 30-45 min |
| e02_functions.rs | Functions | ⭐ | 45-60 min |
| e03_control_flow.rs | Control Flow | ⭐⭐ | 1-1.5 hrs |
| e04_types.rs | Type Operations | ⭐⭐ | 1-1.5 hrs |
| e05_fizzbuzz.rs | Integration/FizzBuzz | ⭐⭐ | 1-2 hrs |

### Solution Files (Reference)

Each exercise has a corresponding solution file in `solutions/` directory.

---

## Key Features

### 1. Python-Centric Design
Every concept is compared to Python equivalents. Side-by-side code examples throughout.

### 2. Progressive Learning
Exercises start simple and gradually increase in difficulty, building on prior knowledge.

### 3. Compiler-Driven Learning
Exercises are designed to generate compiler errors that teach you how Rust's compiler helps.

### 4. Multiple Entry Points
- Quick overview: README.md
- Entry point: START_HERE.md
- Comprehensive learning: notes.md
- Quick lookup: QUICK_REFERENCE.md

### 5. Complete Solutions
All solutions compile and run. Learn by example when you get stuck.

---

## Learning Path

### Optimal 5-Day Schedule

**Day 1 (3-4 hours)**
- Install Rust
- Read: Hello World, Variables & Mutability, Data Types
- Complete: e01_variables.rs

**Day 2 (2-3 hours)**
- Read: Functions
- Complete: e02_functions.rs

**Day 3 (2-3 hours)**
- Read: Control Flow
- Complete: e03_control_flow.rs

**Day 4 (2-3 hours)**
- Read: Type Annotations, Casting
- Complete: e04_types.rs and e05_fizzbuzz.rs

**Day 5 (1-2 hours)**
- Extension challenges
- Review and practice

---

## Quick Start (2 Hours)

If you're in a hurry:

```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/

# 1. Read START_HERE.md (30 min)
cat START_HERE.md

# 2. Skim notes.md sections 1-4 (30 min)
# (Hello World, Variables, Data Types, Functions)

# 3. Complete exercises e01-e03 (60 min)
# (30 min per exercise)
```

---

## Key Concepts

### For Python Developers: 3 Critical Differences

#### 1. Immutability by Default
```python
# Python
x = 5
x = 10  # OK, reassignment is fine
```

```rust
// Rust
let x = 5;
x = 10;  // ERROR! Must use 'let mut'

let mut y = 5;
y = 10;  // OK
```

#### 2. Types Are Mandatory
```python
# Python
def add(a, b):
    return a + b

add(2, 3)      # 5
add("2", "3")  # "23"
```

```rust
// Rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

add(2, 3)      // 5
add("2", "3")  // Compile error!
```

#### 3. Semicolons Control Returns
```python
# Python
def get_five():
    return 5
```

```rust
// Rust - NO semicolon = return value
fn get_five() -> i32 {
    5
}

// Rust - WITH semicolon = discard value, return nothing
fn no_return() {
    5;  // Returns ()
}
```

---

## Topics Covered

### Module 01 Covers These 10 Areas

1. **Installing Rust** - rustup, cargo, rustc
2. **Hello World** - Anatomy of a Rust program, macros, semicolons
3. **Variables & Mutability** - let, let mut, shadowing
4. **Data Types** - i32, f64, bool, char, &str, String, arrays, vectors
5. **Type System** - Inference vs explicit annotation
6. **Constants** - const vs let
7. **Functions** - Parameters, return types, implicit returns
8. **Control Flow** - if/else expressions, loops, ranges, match
9. **String Operations** - &str vs String, conversions
10. **Type Casting** - as operator, conversions, parsing

---

## Statistics

### Learning Materials
- 1659 lines of documentation
- 65+ code examples
- 43+ Python↔Rust comparisons
- 67 major sections
- 53 subsections

### Exercises & Solutions
- 5 exercise files (376 lines)
- 5 solution files (367 lines)
- 42 TODO markers
- All solutions verified compilable

### Total Module
- 15 files
- 2402 lines
- 8-12 hours learning time

---

## Getting Started

### Step 1: Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustc --version
```

### Step 2: Navigate to Module

```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/
```

### Step 3: Start Learning

```bash
# Read the quick start guide
cat START_HERE.md
```

### Step 4: Complete Exercises

```bash
# Example: work on first exercise
cat exercises/e01_variables.rs
rustc exercises/e01_variables.rs
./e01_variables
```

---

## FAQ

### Q: How long will this take?
**A:** 8-12 hours total. Reading is 2-3 hours, exercises are 5-8 hours.

### Q: Do I need to know Rust already?
**A:** No. This module assumes zero Rust knowledge but basic programming understanding.

### Q: Can I learn this in one weekend?
**A:** Yes! Follow the 5-day schedule (adjusted to weekend pace).

### Q: What if I get stuck?
**A:** 
1. Check notes.md for the relevant section
2. Look at the quick reference
3. Review the solution file
4. Experiment and try variations

### Q: After this module, what's next?
**A:** Module 02: Ownership and Borrowing (not yet created, but you'll be ready)

---

## Tips for Success

1. **Don't skip the notes** - They contain crucial Python↔Rust comparisons
2. **Read compiler errors** - They're helpful and specific
3. **Experiment** - Change code and see what breaks
4. **Compare to Python** - The comparisons are intentional
5. **Try before looking at solutions** - You learn more by struggling
6. **Complete all exercises** - Each builds on the previous

---

## File Structure

```
01_getting_started/
├── START_HERE.md              [BEGIN HERE]
├── notes.md                   [PRIMARY LEARNING]
├── README.md                  [OVERVIEW]
├── QUICK_REFERENCE.md         [CHEAT SHEET]
├── FILE_MANIFEST.txt          [FILE GUIDE]
├── exercises/                 [YOUR WORK]
│   ├── e01_variables.rs
│   ├── e02_functions.rs
│   ├── e03_control_flow.rs
│   ├── e04_types.rs
│   └── e05_fizzbuzz.rs
└── solutions/                 [REFERENCE]
    ├── e01_variables.rs
    ├── e02_functions.rs
    ├── e03_control_flow.rs
    ├── e04_types.rs
    └── e05_fizzbuzz.rs
```

---

## Success Criteria

Before moving to the next module, you should be able to:

- [ ] Explain the difference between let, let mut, and const
- [ ] Name all basic types and when to use each
- [ ] Write functions with explicit parameter and return types
- [ ] Use if/else as expressions
- [ ] Create loops (for, while, loop) and work with ranges
- [ ] Cast between types using 'as'
- [ ] Distinguish &str (slice) from String (owned)
- [ ] Read and understand compiler error messages
- [ ] Complete all 5 exercises successfully

---

## Ready to Start?

```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/
cat START_HERE.md
```

Good luck! 🦀

---

**Module Status:** Complete and ready to use
**Created for:** Python engineers learning Rust
**Format:** Markdown + Rust source code
**Total Content:** 2402 lines
**Time Estimate:** 8-12 hours
