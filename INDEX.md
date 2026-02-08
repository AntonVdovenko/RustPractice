# Rust Learning Curriculum for Python ML Engineers

## Module 01: Getting Started with Rust

Complete self-paced learning module for Python developers with zero Rust experience.

**Location:** `/sessions/dreamy-tender-faraday/mnt/Practice/01_getting_started/`

### Module Overview

This module teaches foundational Rust concepts with explicit Python comparisons. Designed for ML engineers who know Python but are new to Rust.

**Learning Time:** 8-12 hours
**Difficulty:** Beginner
**Prerequisites:** Basic programming knowledge (assumed from Python experience)

### Key Topics Covered

1. **Rust Installation & Tools** — rustup, cargo, rustc
2. **Program Structure** — fn main(), macros, semicolons
3. **Variables & Mutability** — let vs let mut vs const
4. **Data Types** — Integers, floats, booleans, characters, strings, collections
5. **Type System** — Inference and explicit annotations
6. **Functions** — Parameters, return types, implicit returns
7. **Control Flow** — if/else expressions, loops, ranges, match
8. **String Operations** — &str vs String
9. **Type Casting** — as operator, conversions
10. **Shadowing** — Variable rebinding

### Files

#### Learning Materials

| File | Purpose | Length |
|------|---------|--------|
| `notes.md` | **Primary learning resource.** Comprehensive guide with Python↔Rust comparisons, code examples, and tables. Start here. | 980 lines |
| `README.md` | Overview, structure, learning path, common issues, tips for success | 343 lines |
| `QUICK_REFERENCE.md` | Syntax reference card, quick lookups, cheat sheet | 336 lines |

#### Exercises (Write/Fix These)

| File | Focus Area | Difficulty | Topics |
|------|-----------|-----------|--------|
| `exercises/e01_variables.rs` | Variables & Mutability | ⭐ | let, let mut, const, shadowing, types |
| `exercises/e02_functions.rs` | Functions | ⭐ | Parameters, return types, format! |
| `exercises/e03_control_flow.rs` | Control Flow | ⭐⭐ | if/else, loops, ranges, match |
| `exercises/e04_types.rs` | Type Operations | ⭐⭐ | Annotations, casting, conversions |
| `exercises/e05_fizzbuzz.rs` | Integration | ⭐⭐ | Everything combined in classic challenge |

#### Solutions (Reference After Trying)

| File | Demonstrates |
|------|--------------|
| `solutions/e01_variables.rs` | Correct variable declarations, mutability patterns |
| `solutions/e02_functions.rs` | Function design, parameter handling, return values |
| `solutions/e03_control_flow.rs` | Loop patterns, conditional expressions, match |
| `solutions/e04_types.rs` | Type annotations, casting, string operations |
| `solutions/e05_fizzbuzz.rs` | Integrated solution + extension challenges |

### How to Use This Module

#### Step 1: Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustc --version  # Verify installation
```

#### Step 2: Read the Notes

Read `notes.md` in sections:
1. Installing Rust
2. Hello World & program anatomy
3. Variables and mutability
4. Data types
5. Functions
6. Control flow

Take notes on differences from Python.

#### Step 3: Work Through Exercises

For each exercise file (e01 through e05):

```bash
# 1. Examine the exercise
cat exercises/e0X_topic.rs

# 2. Read the TODO comments
# 3. Fix/implement the code

# 4. Try to compile (errors guide you!)
rustc exercises/e0X_topic.rs

# 5. Run the compiled program
./e0X_topic

# 6. If stuck, review notes section
# 7. If still stuck, check solution

# 8. Compare your solution to the official one
diff -u solutions/e0X_topic.rs your_version.rs
```

#### Step 4: Understand the Solutions

Once you've attempted an exercise:

```bash
# Read the solution
cat solutions/e0X_topic.rs

# Compile and run it
rustc solutions/e0X_topic.rs && ./e0X_topic

# Understand the patterns used
# Compare to your attempt
```

#### Step 5: Practice Extensions

Try the extension challenges in exercises (especially e05_fizzbuzz):

- FizzBuzz with custom divisors
- FizzBuzz summary function
- Temperature converter
- Prime number checker

### Key Concepts for Python Developers

#### Concept 1: Explicit Mutability

**Python:** Everything is mutable by default
```python
x = 5
x = 10  # No problem
```

**Rust:** Immutable by default, must explicitly opt-in to mutability
```rust
let x = 5;
x = 10;  // ERROR!

let mut y = 5;
y = 10;  // OK
```

**Why it matters:** Rust prevents unintended mutations that cause bugs.

#### Concept 2: Type System

**Python:** Dynamic typing (runtime)
```python
def add(a, b):
    return a + b

add(2, 3)      # Works: 5
add("a", "b")  # Works: "ab"
add(2, "3")    # Works: TypeError at runtime
```

**Rust:** Static typing (compile-time)
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

add(2, 3)      // Works
add("a", "b")  // Compile error!
add(2, "3")    // Compile error!
```

**Why it matters:** Catch errors before running the code.

#### Concept 3: Semicolons = Statement vs Expression

**Python:** No distinction (all statements return None implicitly)
```python
def get_value():
    return 5

def no_return():
    5  # Returns None
```

**Rust:** Semicolon converts expression to statement
```rust
fn get_value() -> i32 {
    5  // No semicolon: returns 5
}

fn no_return() {
    5;  // Semicolon: discards value, returns ()
}
```

**Why it matters:** Rust forces you to be explicit about what you return.

#### Concept 4: Owned vs Borrowed Strings

**Python:** One string type for everything
```python
s = "hello"      # Immutable
s2 = str(s)      # New string
```

**Rust:** Two string types
```rust
let s1: &str = "hello";              // Immutable slice (no ownership)
let s2: String = String::from("hi"); // Owned (mutable)
let s3 = s1.to_string();             // Convert slice to owned
```

**Why it matters:** Memory safety and efficiency.

### Learning Objectives Checklist

By the end of this module, you should be able to:

**Knowledge:**
- [ ] Explain `let` vs `let mut` vs `const`
- [ ] Name Rust's basic types and their Python equivalents
- [ ] Describe how type checking works in Rust vs Python
- [ ] Explain what &str and String are, and when to use each

**Skills:**
- [ ] Write functions with explicit parameter and return types
- [ ] Use if/else as expressions to compute values
- [ ] Create loops with for, while, and loop
- [ ] Cast between numeric types using `as`
- [ ] Read and understand Rust compiler error messages

**Practice:**
- [ ] Complete all 5 exercises without referencing solutions
- [ ] Fix 10+ compiler errors independently
- [ ] Write FizzBuzz from scratch in Rust
- [ ] Attempt at least 2 extension challenges

### Common Pitfalls

| Pitfall | Prevention |
|---------|-----------|
| Forgetting `mut` | Remember: immutable by default! |
| Missing type annotations on function parameters | Always annotate function parameters |
| Semicolon causing wrong return type | No semicolon on final expression = return value |
| Confusing &str and String | Reference material: String slice is borrowed, String is owned |
| Not reading compiler errors carefully | Rust errors are helpful—read them fully |
| Trying to modify immutable variables | Use `let mut` if you need to reassign |

### Progression Path

```
START
  ↓
Read notes.md (sections 1-4)
  ↓
Exercise e01: Variables [EASY]
  ↓
Exercise e02: Functions [EASY]
  ↓
Read notes.md (sections 5-7)
  ↓
Exercise e03: Control Flow [MEDIUM]
  ↓
Read notes.md (sections 8-10)
  ↓
Exercise e04: Types [MEDIUM]
  ↓
Exercise e05: FizzBuzz [MEDIUM]
  ↓
Extension Challenges [HARD]
  ↓
READY FOR MODULE 02: Ownership
```

### Time Estimates

| Activity | Time |
|----------|------|
| Reading notes.md | 2-3 hours |
| Exercise e01 | 30-45 min |
| Exercise e02 | 45-60 min |
| Exercise e03 | 1-1.5 hours |
| Exercise e04 | 1-1.5 hours |
| Exercise e05 (FizzBuzz) | 1-2 hours |
| Extensions | 1-2 hours |
| Review & practice | 1-2 hours |
| **Total** | **8-12 hours** |

### If You Get Stuck

1. **Read the compiler error carefully** — It tells you exactly what's wrong
2. **Check the Quick Reference** (`QUICK_REFERENCE.md`) for syntax
3. **Review the relevant notes.md section** — Includes Python comparisons
4. **Look at a solution file** — But try to understand WHY it works
5. **Break it down** — Solve part of the problem, compile, then add more

### Ready for the Next Module?

After completing all exercises:

- [ ] e01: Variables compiles and runs
- [ ] e02: Functions compiles and runs
- [ ] e03: Control Flow compiles and runs
- [ ] e04: Types compiles and runs
- [ ] e05: FizzBuzz compiles and runs
- [ ] You can explain `let` vs `let mut`
- [ ] You understand type annotations
- [ ] You can read basic Rust error messages

**Then:** Proceed to Module 02: Ownership and Borrowing

### Additional Resources

**Inside this module:**
- `notes.md` — Comprehensive learning material
- `QUICK_REFERENCE.md` — Syntax cheat sheet
- `solutions/` — Reference implementations

**Official Rust Resources:**
- [The Rust Book](https://doc.rust-lang.org/book/) — Official guide
- [Rust Playground](https://play.rust-lang.org/) — Online compiler
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — Example-driven learning

**For Python Developers:**
- Compare Rust's type system to Python's typing module
- Compare Rust's ownership to Python's garbage collection
- Note: Rust compilation is one-time, Python interprets at runtime

### File Descriptions in Detail

#### notes.md (980 lines)

**The primary learning resource.** Covers all topics with:
- Side-by-side Python ↔ Rust code examples
- Detailed explanations
- Tables comparing concepts
- Code blocks demonstrating each feature
- Real-world use cases and design patterns
- Section on "Why this matters" for each major concept

**Structure:**
1. Installation (tools, verification, project setup)
2. Hello World anatomy (macros, semicolons, entry point)
3. Variables (mutability, shadowing, scoping)
4. Data types (integers, floats, booleans, chars, strings, arrays, vectors)
5. Type inference vs annotation (when needed, type requirements)
6. Constants vs variables (differences, use cases)
7. Functions (parameters, return types, implicit returns)
8. Control flow (if/else expressions, loops, ranges, match)
9. Shadowing (rebinding variables with new types)
10. Comments (single, multi-line, documentation)
11. Quick reference tables throughout

#### README.md (343 lines)

**Module overview and learning guide.** Contains:
- Directory structure explanation
- Learning path walkthrough
- How to work on exercises
- Key concepts for Python developers
- Compilation guide and error reading tips
- Common issues and solutions
- Extension challenges
- Quick reference syntax guide
- Tips for success

#### QUICK_REFERENCE.md (336 lines)

**Handy syntax cheat sheet.** Includes:
- Variable syntax (let, let mut, const)
- Basic types with examples
- Function signatures
- Control flow patterns
- String operations
- Collections
- Type casting and conversions
- Macros with !
- Operators (arithmetic, comparison, logical)
- Common patterns (even/odd, max, divisibility, etc.)
- Python ↔ Rust translation table
- Debugging techniques
- Module 01 checklist

#### Exercises e01-e05

Each exercise file:
- Has a detailed comment block explaining the task
- Contains TODO markers showing what to implement
- Is designed to teach one or two core concepts
- Has expected output shown in comments
- Progresses in difficulty

**e01_variables.rs:**
- Fix immutable variable reassignments
- Add mut keyword
- Correct type mismatches
- Practice shadowing
- Topics: let, let mut, const, type annotations

**e02_functions.rs:**
- Write function signatures from scratch
- Implement function bodies
- Use format!() macro
- Practice if/else expressions
- Topics: fn, parameters, return types, format!, expressions

**e03_control_flow.rs:**
- Implement using if/else expressions
- Create loops (for, while)
- Use ranges
- Practice FizzBuzz logic
- Topics: if/else, loops, ranges, pattern matching

**e04_types.rs:**
- Fix type annotation issues
- Practice casting with as
- Understand &str vs String
- Convert between types
- Topics: explicit types, casting, string conversions, parse()

**e05_fizzbuzz.rs:**
- Implement complete FizzBuzz
- Demonstrate all learned concepts
- Includes extension challenges
- Topics: functions, loops, conditionals, strings (all combined)

#### Solutions e01-e05

Reference implementations that:
- Compile and run without errors
- Demonstrate best practices
- Include explanatory comments
- Show alternative approaches
- Include extension implementations (especially e05)

### Success Criteria

**Completion:**
- All 5 exercises compile without errors
- All exercises produce correct output
- You understand your own solutions and can modify them

**Mastery:**
- You could explain the solution to someone else
- You could write similar programs from scratch
- You understand WHY each line of code is needed
- You can predict what errors occur and why

### Next Steps

After Module 01, you're ready for:

**Module 02: Ownership and Borrowing**
- References and dereferencing
- Borrowing rules
- Lifetimes (introduction)
- Ownership transfer
- Mutable references

**Module 03: Structs and Pattern Matching**
- Defining structs
- Struct methods
- Associated functions
- Pattern matching with match
- Destructuring

**Module 04: Error Handling**
- Result and Option types
- The ? operator
- Error propagation
- Unwrap, expect, unwrap_or

**Module 05: Collections and Iterators**
- Vectors, HashMaps, BTreeMap
- Iterator adapters
- Functional programming patterns
- Performance considerations

---

**Created for:** Python ML Engineers learning Rust
**Level:** Beginner
**Status:** Complete (2402 total lines across all files)
**Last Updated:** 2025

Good luck! 🦀
