# Module 03: Structs, Enums & Pattern Matching

## Overview

This module covers the **core data modeling** features in Rust, essential for building type-safe, expressive systems. As a Python ML engineer, you'll recognize these concepts but find them more powerful and precise in Rust.

## Contents

### 📚 Learning Materials

**`notes.md`** — Comprehensive guide covering:
- **Structs**: Definition, instantiation, field shorthand, update syntax, tuple/unit variants, methods, impl blocks, associated functions, derive macros
- **Enums**: Rich variant types, comparison to Python's enum module, methods on enums
- **Option<T>**: The gold standard for null-safe programming
- **Pattern Matching**: Exhaustive matching, destructuring, guards, if let/while let

Each section includes Python comparisons to bridge your existing knowledge.

### 🎯 Exercises

**`exercises/`** directory contains 5 progressive exercises:

#### e01_structs.rs
Focus: Defining structs, implementing methods, using derive macros
- Create a `Rectangle` struct with methods for area, perimeter, and square checking
- Create a `User` struct with adult verification
- Understand the difference between `impl` methods and associated functions

**Key concepts**: `impl` blocks, `&self`, `&mut self`, `Self`, derive macros

#### e02_enums.rs
Focus: Enum variants with data, methods on enums, exhaustive matching
- Model shapes (Circle, Rectangle, Triangle) with an `area()` method
- Implement a Color enum and compose it with shapes
- Practice pattern matching with different data types

**Key concepts**: Enum variants, match expressions, tuple/struct variants

#### e03_option.rs
Focus: Safe handling of optional values
- Find users by name or ID
- Implement safe division
- Practice Option methods: `map()`, `and_then()`, `unwrap_or()`
- Chain operations safely

**Key concepts**: `Option<T>`, pattern matching, method chains

#### e04_pattern_matching.rs
Focus: Complex pattern matching, destructuring, guards
- Handle events with full pattern matching
- Describe locations using match guards (quadrants, axes)
- Model an ML training status (very ML-relevant!)
- Use `if let` and `while let` shorthands

**Key concepts**: Match guards, nested patterns, destructuring, `if let`, `while let`

#### e05_modeling_challenge.rs ⭐ (CAPSTONE)
Focus: Integrate everything into a real-world ML system
- Model a Dataset, ModelConfig, and TrainingStatus
- Build a Pipeline struct that orchestrates training
- Implement state transitions (NotStarted → InProgress → Completed/Failed)
- Highly relevant to your ML background!

**Key concepts**: Struct composition, enum state machines, impl methods, pattern matching

### ✅ Solutions

**`solutions/`** directory contains complete, tested solutions for all exercises:

- `s01_structs.rs` — Rectangle and User implementations
- `s02_enums.rs` — Shape and Color enums with methods
- `s03_option.rs` — Option-based safe operations
- `s04_pattern_matching.rs` — Event handling and status tracking
- `s05_modeling_challenge.rs` — Full ML pipeline system

All solutions compile cleanly and run without warnings.

## How to Use This Module

### Recommended Workflow

1. **Read the notes** (`notes.md`)
   - Focus on Python comparisons—they highlight key differences
   - Understand the conceptual model before coding

2. **Complete exercises in order**
   - Start with e01 (basic structs)
   - Progress through e02-e04 (enums, patterns)
   - Finish with e05 (capstone challenge)
   - Each exercise has TODO markers—follow them

3. **Check solutions when stuck**
   - Use solutions for reference, not copying
   - Try to understand WHY the solution works
   - Run the solution and observe the output

4. **Experiment and extend**
   - Try the bonus challenges at the end of each exercise
   - Combine concepts from multiple exercises
   - Write your own enum-based state machine

## Compilation & Running

Each exercise and solution is a standalone `.rs` file. To compile and run:

```bash
# From the exercises directory
rustc e01_structs.rs -o e01 && ./e01

# Or with cargo (in a larger project)
cargo run --example e01_structs
```

### Expected Output Examples

**e01_structs.rs:**
```
=== Rectangle Tests ===
Rectangle: 10 x 5
Area: 50
Perimeter: 30
Is square? false

Square: 4 x 4
Area: 16
Perimeter: 16
Is square? true
...
```

**e05_modeling_challenge.rs:**
```
=== ML Pipeline Modeling Challenge ===

Dataset: MNIST (100 MB, 60000 samples)
Config: CNN (lr=0.001, batch_size=32, epochs=100)

=== Starting Training ===

=== Pipeline Report ===
Dataset: MNIST (100 MB, 60000 samples)
Config: CNN (lr=0.001, batch_size=32, epochs=100)
Status: Epoch 10 | Loss: 1.1223 | Acc: 23.5% | Time: 100s
...
=== ML Training Status ===
Epoch 5/100 | Loss: 0.42 | Acc: 10.0% | Time: 50s
  Complete? false
  Progress: 5.0%
```

## Key Takeaways for ML Engineers

1. **Structs** organize data; **enums** represent state
   - Use structs for entities (Dataset, Model)
   - Use enums for states (Training, Completed, Failed)

2. **Pattern matching** is exhaustive—the compiler catches incomplete cases
   - This prevents "forgot to handle one case" bugs
   - Much safer than Python's if-elif chains

3. **Option<T>** replaces None with type safety
   - No more AttributeError surprises
   - Explicitly handle Some/None at compile time

4. **Derive macros** save boilerplate
   - `#[derive(Debug, Clone, PartialEq)]` generates implementations
   - Much faster than manually writing methods

5. **Type systems enable domain modeling**
   - Rust forces you to think carefully about data
   - But the compiler rewards you with bulletproof code

## Common Pitfalls

### 1. Moving values into enums
```rust
let s = String::from("hello");
let msg = Message::Text(s);
// s is now moved—you can't use it!
```

### 2. Forgetting to handle all match arms
```rust
match status {
    Status::Active => println!("active"),
    // ERROR: Status::Inactive not handled (compiler catches this!)
}
```

### 3. Option methods require careful thought
```rust
let x = Some(5);
let y = x.unwrap();  // Panics if None!
// Better: let y = x.unwrap_or(0);
```

### 4. Struct field init shorthand only works for matching names
```rust
let name = String::from("Alice");
let user = User { name, age: 30 };  // ✓ Correct
let user = User { age: 30, name };  // ✓ Also correct
```

## Practice Progression

```
e01: Basic structs and methods
        ↓
e02: Enums with different variants
        ↓
e03: Option<T> for safe optional values
        ↓
e04: Pattern matching and destructuring
        ↓
e05: Capstone—integrate everything!
        ↓
Bonus: Build your own projects using these patterns
```

## What's Next?

After mastering this module, you'll be ready for:
- **Module 04**: Error handling with Result<T, E>
- **Module 05**: Traits—generics with behavior
- **Module 06**: Lifetimes—safe references in complex scenarios

## Resources

Within this module:
- `notes.md` — Detailed conceptual guide
- Exercise TODO comments — Step-by-step guidance
- Solutions — Reference implementations
- This README — Navigation and tips

## Tips for Success

1. **Don't skip the notes** — Python comparisons are crucial for your background
2. **Complete exercises before looking at solutions** — Learn by doing
3. **Experiment with derive macros** — Add/remove them and see what breaks
4. **Model real ML problems** — Build your own enum-based state machines
5. **Embrace exhaustiveness** — The compiler is your friend, not your enemy

---

**Happy learning!** By the end of this module, you'll understand why Rust developers love pattern matching and enums. You'll never want to debug a "forgot to handle one case" bug again!
