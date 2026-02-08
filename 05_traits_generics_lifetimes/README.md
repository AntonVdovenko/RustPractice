# Module 05: Traits, Generics & Lifetimes

## Overview

This module covers three fundamental Rust concepts that enable powerful, type-safe abstractions:

- **Traits**: Rust's answer to interfaces/protocols — define behavior that types can implement
- **Generics**: Write code once that works with many types — with zero runtime cost
- **Lifetimes**: Help the borrow checker understand reference validity

This material is designed for Python ML Engineers learning Rust. We translate concepts from Python's `abc`, `typing.Generic`, and duck typing into Rust's type system.

## Structure

```
05_traits_generics_lifetimes/
├── notes.md              # Comprehensive learning material
├── exercises/            # 5 progressive exercises
│   ├── e01_traits.rs         # Trait basics
│   ├── e02_generics.rs       # Generic functions & structs
│   ├── e03_trait_objects.rs  # Dynamic dispatch
│   ├── e04_lifetimes.rs      # Lifetime annotations
│   └── e05_integration.rs    # Capstone project
└── solutions/            # Complete working solutions
    ├── s01_traits.rs
    ├── s02_generics.rs
    ├── s03_trait_objects.rs
    ├── s04_lifetimes.rs
    └── s05_integration.rs
```

## Learning Path

### Phase 1: Understanding Concepts (Read `notes.md`)

Start with the comprehensive notes that cover:
- What traits are and how they compare to Python's ABCs and Protocols
- Generic functions and structs vs Python's typing system
- Why lifetimes exist and how to use them
- Practical examples throughout

**Key sections:**
1. Traits (with Python comparisons)
2. Generics (monomorphization explained)
3. Lifetimes (practical and simple)
4. Common traits from std
5. Python → Rust translation guide

### Phase 2: Hands-On Exercises

Work through exercises in order. Each builds on previous knowledge:

#### e01_traits.rs: Trait Fundamentals
- Define a trait and implement for multiple types
- Use traits as parameters (static dispatch)
- Create trait objects (dynamic dispatch)
- Understand `Display` and custom trait implementations

**Key concepts:**
- Trait definition syntax
- `impl Trait for Type`
- `&dyn Trait` for runtime polymorphism
- `impl Trait` parameter syntax

**Time estimate:** 30-45 minutes

#### e02_generics.rs: Generic Programming
- Write generic functions (find largest item)
- Create generic structs and enums
- Use trait bounds to restrict generic types
- Understand monomorphization

**Key concepts:**
- Generic function syntax `fn foo<T>(x: T)`
- Generic struct definition `struct Point<T>`
- Trait bounds `where T: Trait`
- Multiple trait bounds with `+`

**Time estimate:** 45-60 minutes

#### e03_trait_objects.rs: Dynamic Dispatch
- Compare static vs dynamic dispatch
- Use `&dyn Trait` to store different types
- Create a Canvas that holds mixed shape types
- Understand the performance trade-offs

**Key concepts:**
- Trait object creation `Box<dyn Trait>`
- Slice of trait objects `&[&dyn Trait]`
- When to use dynamic vs static dispatch
- Runtime costs of vtables

**Time estimate:** 30-45 minutes

#### e04_lifetimes.rs: Lifetime Annotations
- Add lifetime annotations where needed
- Create structs that hold references
- Understand lifetime elision rules
- Work with `'static` lifetime

**Key concepts:**
- Lifetime annotation syntax `'a`
- Struct lifetimes `struct TextRef<'a>`
- Lifetime elision rules (when compiler infers)
- The `'static` lifetime

**Time estimate:** 45-60 minutes

#### e05_integration.rs: Capstone Project
- Build a ModelRegistry for ML models
- Combine traits, generics, and lifetimes
- Create a real-world system design

**Key concepts:**
- Generic containers with trait bounds
- Trait objects for heterogeneous collections
- Lifetimes in helper functions
- Complex real-world patterns

**Time estimate:** 60-90 minutes

## How to Use Exercises

Each exercise file has:
- **TODO comments** - sections you need to implement
- **Main function** - demonstrates your implementation
- **Tests** - verify correctness

### Workflow

1. **Read the exercise header** - understand what you'll build
2. **Implement the TODOs** - fill in the code
3. **Run your code** - `rustc e01_traits.rs && ./e01_traits`
4. **Run tests** - `rustc --test e01_traits.rs && ./e01_traits`
5. **Check the solution** - compare with `solutions/s01_traits.rs`

## Solutions

Each solution file is **fully working** and demonstrates:
- Complete implementations of all requirements
- Best practices and idiomatic Rust
- Comprehensive test coverage
- Comments explaining key decisions

Use solutions to:
- Verify your approach
- Learn idiomatic patterns
- Understand edge cases
- See test examples

## Key Concepts Explained Simply

### Traits: Like Python's Interfaces

**Python:**
```python
from abc import ABC, abstractmethod

class Pet(ABC):
    @abstractmethod
    def speak(self) -> str:
        pass
```

**Rust:**
```rust
trait Pet {
    fn speak(&self) -> String;
}
```

### Generics: Zero-Cost Abstractions

**What happens:**
```rust
fn largest<T: PartialOrd>(items: &[T]) -> T { }

fn main() {
    largest(&[1, 2, 3]);        // generates largest_i32
    largest(&[1.1, 2.2, 3.3]);  // generates largest_f64
}
```

The compiler **copies the code** for each type, no runtime cost!

### Lifetimes: Reference Safety

**The problem:**
```rust
fn broken() -> &String {  // ERROR: Which String?
    let s = String::from("hello");
    &s  // s is dropped here, reference would be invalid
}
```

**The solution:**
```rust
fn fixed<'a>(s: &'a String) -> &'a str {  // OK: return part of input
    &s[0..5]
}
```

## Python ML Engineer Specific Notes

### From Python to Rust Thinking

**Python's type hints:**
```python
from typing import List, TypeVar, Generic

T = TypeVar('T')

def process(items: List[T]) -> T:
    return items[0]
```

**Rust equivalent:**
```rust
fn process<T>(items: &[T]) -> T
where
    T: Clone,  // T must be cloneable
{
    items[0].clone()
}
```

Key difference: Rust types are **enforced at compile time**.

### Traits vs Duck Typing

**Python (duck typing):**
```python
def process(obj):  # Accepts anything with .predict()
    return obj.predict(data)
```

**Rust (trait-based):**
```rust
trait Model {
    fn predict(&self, data: &[f64]) -> f64;
}

fn process<M: Model>(model: &M, data: &[f64]) -> f64 {
    model.predict(data)
}
```

This is safer because the compiler enforces the contract.

### Building ML Model Registries

Exercise e05 shows exactly how to build a registry for different model types:

```rust
struct ModelRegistry {
    models: Vec<Box<dyn Model>>,  // Mixed types!
}

impl ModelRegistry {
    fn register(&mut self, model: Box<dyn Model>) {
        self.models.push(model);
    }

    fn best_accuracy(&self) -> Option<f64> {
        self.models.iter().map(|m| m.accuracy()).max()
    }
}
```

## Common Questions

### "When do I use `impl Trait` vs `&dyn Trait`?"

**Use `impl Trait` (static dispatch):**
- Single type at compile time
- Maximum performance
- Can use generics in return types

**Use `&dyn Trait` (dynamic dispatch):**
- Mix different types at runtime
- Small performance cost (vtable lookup)
- Needed for heterogeneous collections

### "Do I need to write lifetimes everywhere?"

No! The compiler infers lifetimes in most cases. You only write them when:
- A function returns a reference from multiple inputs
- A struct holds a reference

### "What's the difference between `'static` and other lifetimes?"

`'static` means the reference lives for the entire program. Other lifetimes are relative to some scope.

```rust
let s: &'static str = "hello";  // String literals are 'static
let s: &str = "hello";           // Still valid but not explicitly 'static
```

## Testing Your Knowledge

After each exercise:
1. Can you explain the concept in your own words?
2. Can you modify the code to do something different?
3. Can you spot the lifetime issues in broken code?
4. Can you implement a simple version yourself?

## Advanced Topics (Not Covered)

Once you're comfortable:
- Associated types in traits
- Higher-ranked trait bounds (`for<'a>`)
- Variance and covariance in lifetimes
- Trait objects and object safety
- Advanced generic patterns (newtype, phantom types)

## Resources for Deeper Learning

- **The Rust Book**: https://doc.rust-lang.org/book/ (Chapters 10, 17, 19)
- **Rustlings**: Interactive Rust learning (traits, generics exercises)
- **Exercism Rust Track**: More practice problems
- **Rust by Example**: Practical examples for all concepts

## Tips for Success

1. **Read the notes first** - understand the concepts before coding
2. **Don't skip exercises** - each builds on the previous
3. **Experiment** - modify code to see what breaks
4. **Use the compiler** - error messages are very helpful in Rust
5. **Compare with solutions** - see idiomatic patterns
6. **Write tests** - practice the testing approach used in solutions

## Notes Customized for ML Engineers

The comprehensive `notes.md` includes:
- Python ABC → Rust trait translation
- Python typing.Generic → Rust generics explanation
- Protocol vs Trait comparison
- How Python's duck typing relates to Rust's traits
- Real ML use cases (model registries, pipelines)

## Summary

After completing this module, you'll understand:

- How to design with traits (like interfaces in other languages)
- How to write generic, reusable code with compile-time guarantees
- How lifetimes ensure memory safety without garbage collection
- How to combine all three for powerful abstractions
- Real-world patterns for ML frameworks in Rust

These are the foundation for all intermediate and advanced Rust programming. Master them and you'll be able to build efficient, safe, and elegant systems.

---

**Happy learning! Remember: The Rust compiler is your friend. Read its error messages carefully.**
