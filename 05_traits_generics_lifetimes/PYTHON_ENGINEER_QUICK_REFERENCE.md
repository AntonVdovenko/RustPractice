# Quick Reference: Python to Rust (Traits, Generics, Lifetimes)

## Cheat Sheet for Python ML Engineers

This quick reference maps Python concepts to Rust equivalents for Module 05.

---

## Traits: Interfaces & Protocols

### Python: Abstract Base Classes

```python
from abc import ABC, abstractmethod

class DataProcessor(ABC):
    @abstractmethod
    def process(self, data: list[float]) -> float:
        pass

    def info(self) -> str:
        return "Base processor"
```

### Rust: Traits

```rust
trait DataProcessor {
    fn process(&self, data: &[f64]) -> f64;

    fn info(&self) -> String {
        "Base processor".to_string()
    }
}
```

**Key differences:**
- `trait` instead of `ABC`
- No `@abstractmethod` (all methods in trait signature are abstract)
- Default implementations can be provided directly
- Must explicitly `impl Trait for Type`

---

### Python: Protocols (Structural Typing)

```python
from typing import Protocol

class Trainable(Protocol):
    def train(self) -> None: ...
    def evaluate(self) -> float: ...

# Any class with these methods works!
class MyModel:
    def train(self) -> None: ...
    def evaluate(self) -> float: ...

def fit(obj: Trainable) -> None:
    obj.train()
```

### Rust: Traits + Trait Objects

```rust
trait Trainable {
    fn train(&mut self);
    fn evaluate(&self) -> f64;
}

struct MyModel { }
impl Trainable for MyModel {
    fn train(&mut self) { }
    fn evaluate(&self) -> f64 { 0.95 }
}

fn fit(obj: &mut dyn Trainable) {
    obj.train();
}
```

---

## Generics: Type Parameters

### Python: TypeVar and Generic

```python
from typing import TypeVar, Generic, List

T = TypeVar('T')

def find_max(items: List[T]) -> T:
    return max(items)

class Container(Generic[T]):
    def __init__(self):
        self.items: List[T] = []

    def add(self, item: T) -> None:
        self.items.append(item)
```

### Rust: Generic Functions & Structs

```rust
fn find_max<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut max = items[0];
    for &item in &items[1..] {
        if item > max { max = item; }
    }
    max
}

struct Container<T> {
    items: Vec<T>,
}

impl<T> Container<T> {
    fn add(&mut self, item: T) {
        self.items.push(item);
    }
}
```

**Key differences:**
- Rust generics are compiled separately for each type (monomorphization)
- Must specify trait bounds for what operations you can do
- No runtime overhead (code is duplicated at compile time)

---

## Trait Bounds: Constraints on Generics

### Python: Protocol Requirements

```python
from typing import TypeVar, Protocol

T = TypeVar('T', bound='Printable')

class Printable(Protocol):
    def __str__(self) -> str: ...

def print_item(item: T) -> None:
    print(str(item))
```

### Rust: Trait Bounds

```rust
use std::fmt::Display;

fn print_item<T: Display>(item: T) {
    println!("{}", item);
}

// Multiple bounds
fn process<T: Clone + Display>(item: T) {
    let cloned = item.clone();
    println!("{}", cloned);
}

// With where clause
fn process<T>(item: T)
where
    T: Clone + Display,
{
    let cloned = item.clone();
    println!("{}", cloned);
}
```

---

## Dynamic vs Static Dispatch

### Python: Always Dynamic

```python
def process(obj):  # Type checked at runtime
    return obj.predict([1.0, 2.0])

# Can pass any object with predict()
process(neural_net)
process(decision_tree)
process(linear_model)
```

### Rust: Choose Your Dispatch

**Static (like C++ templates):**
```rust
fn process<T: Model>(model: &T, data: &[f64]) -> f64 {
    model.predict(data)  // Compiler knows T
}

// Compiler generates 3 versions of this function
process(&neural_net, &data);
process(&decision_tree, &data);
process(&linear_model, &data);
```

**Dynamic (like Python):**
```rust
fn process(model: &dyn Model, data: &[f64]) -> f64 {
    model.predict(data)  // Type determined at runtime
}

// Runtime dispatch - one function
process(&neural_net, &data);
process(&decision_tree, &data);
process(&linear_model, &data);
```

**Mixed in collections:**
```rust
// Python: always mixed
models = [NeuralNet(), DecisionTree(), LinearModel()]

// Rust: must choose
// Static (same type):
let models: Vec<NeuralNet> = vec![...];

// Dynamic (mixed types):
let models: Vec<Box<dyn Model>> = vec![
    Box::new(NeuralNet()),
    Box::new(DecisionTree()),
    Box::new(LinearModel()),
];
```

---

## Lifetimes: Reference Safety

### Python: Garbage Collected (Don't Think About It)

```python
class TextProcessor:
    def __init__(self, text: str):
        self.text = text  # Text lives as long as object

    def get_first_word(self) -> str:
        return self.text.split()[0]

processor = TextProcessor("hello world")
word = processor.get_first_word()  # Always valid
```

### Rust: Explicit Lifetimes

```rust
struct TextProcessor<'a> {
    text: &'a str,  // Lifetime parameter
}

impl<'a> TextProcessor<'a> {
    fn new(text: &'a str) -> Self {
        TextProcessor { text }
    }

    fn get_first_word(&self) -> &'a str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}

fn main() {
    let text = String::from("hello world");
    let processor = TextProcessor::new(&text);
    let word = processor.get_first_word();
    println!("{}", word);  // word only valid while text exists
}
```

**Key insight:** Rust prevents you from returning invalid references at **compile time**, not runtime.

---

## Common Function Signatures

### Python

```python
def process(model: Model) -> float: ...
def process(models: list[Model]) -> list[float]: ...
def process(models: Iterable[Model]) -> float: ...
```

### Rust Equivalents

```rust
// Single owned value
fn process(model: Model) -> f64 { }

// Borrowed reference
fn process(model: &Model) -> f64 { }

// Mutable reference
fn process(model: &mut Model) -> f64 { }

// Slice of references
fn process(models: &[Model]) -> f64 { }

// Generic over any iterator
fn process<I: IntoIterator<Item=Model>>(models: I) -> f64 { }

// Trait object (mixed types)
fn process(model: &dyn Model) -> f64 { }
```

---

## Deriving Traits (Automatic Implementations)

### Rust's `#[derive]` Macro

```rust
// Instead of implementing manually:
#[derive(Clone, Debug, PartialEq, Eq, Default)]
struct Point {
    x: i32,
    y: i32,
}

// You get automatic implementations of:
// - Clone (copying)
// - Debug (debugging output)
// - PartialEq (==, !=)
// - Eq (equality)
// - Default (Point::default())
```

**No Python equivalent** — Python doesn't have compile-time code generation like this.

---

## Common Traits in Std

| Trait | Python Equivalent | Usage |
|-------|------------------|-------|
| `Display` | `__str__` | Pretty printing |
| `Debug` | `__repr__` | Developer printing |
| `Clone` | `copy.copy()` | Copying values |
| `Copy` | N/A | Automatic copy |
| `PartialEq` | `__eq__` | Equality `==` |
| `Eq` | `__eq__` (total) | Complete equality |
| `PartialOrd` | `__lt__`, etc | Ordering (partial) |
| `Ord` | `__lt__`, etc | Complete ordering |
| `Default` | `__init__` defaults | Create default |
| `Iterator` | `__iter__` | Loop over items |
| `From<T>` | Type conversion | From another type |
| `Into<T>` | Type conversion | Into another type |

---

## Pattern Matching (Bonus: Error Handling)

### Python: Exceptions

```python
def divide(a: float, b: float) -> float:
    if b == 0:
        raise ValueError("Division by zero")
    return a / b

try:
    result = divide(10, 0)
except ValueError as e:
    print(f"Error: {e}")
```

### Rust: Result Type

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

match divide(10.0, 0.0) {
    Ok(result) => println!("Result: {}", result),
    Err(e) => println!("Error: {}", e),
}

// Or use ? for early return
fn compute() -> Result<f64, String> {
    let result = divide(10.0, 2.0)?;  // Unwrap or return error
    Ok(result * 2.0)
}
```

---

## ML-Specific Examples

### Model Registry (Dynamic)

**Python:**
```python
class ModelRegistry:
    def __init__(self):
        self.models = []

    def register(self, model):
        self.models.append(model)

    def best_accuracy(self) -> float:
        return max(m.accuracy() for m in self.models)
```

**Rust:**
```rust
struct ModelRegistry {
    models: Vec<Box<dyn Model>>,
}

impl ModelRegistry {
    fn new() -> Self {
        ModelRegistry { models: Vec::new() }
    }

    fn register(&mut self, model: Box<dyn Model>) {
        self.models.push(model);
    }

    fn best_accuracy(&self) -> Option<f64> {
        self.models.iter()
            .map(|m| m.accuracy())
            .max_by(|a, b| a.partial_cmp(b).unwrap())
    }
}
```

### Generic Pipeline

**Python:**
```python
def pipeline(data: list[float], *transforms: Transform) -> list[float]:
    result = data
    for transform in transforms:
        result = transform.apply(result)
    return result
```

**Rust:**
```rust
fn pipeline<T: Transform>(
    mut data: Vec<f64>,
    transforms: &[&T],
) -> Vec<f64> {
    for transform in transforms {
        data = transform.apply(data);
    }
    data
}

// Or with trait objects
fn pipeline(
    mut data: Vec<f64>,
    transforms: &[&dyn Transform],
) -> Vec<f64> {
    for transform in transforms {
        data = transform.apply(data);
    }
    data
}
```

---

## When You Need Lifetimes

You need lifetime annotations when:

1. **Function returns a reference** from one of its inputs
   ```rust
   fn first_word<'a>(s: &'a str) -> &'a str { }
   ```

2. **Struct holds a reference**
   ```rust
   struct TextRef<'a> {
       text: &'a str,
   }
   ```

3. **Multiple references in a function** where you return one
   ```rust
   fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { }
   ```

**You don't need them when:**
- You return owned values
- You take references but don't return references
- You only have one input reference

---

## Common Errors & Fixes

### Error: Ambiguous Lifetimes

```rust
// ❌ ERROR: Which input lifetime?
fn longest(x: &str, y: &str) -> &str { }

// ✓ FIXED: Explicit lifetime
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { }
```

### Error: Reference Outlives Source

```rust
// ❌ ERROR: s is dropped, reference invalid
fn broken() -> &String {
    let s = String::from("hello");
    &s
}

// ✓ FIXED: Return owned String
fn fixed() -> String {
    String::from("hello")
}

// ✓ FIXED: Take reference from outside
fn fixed<'a>(s: &'a String) -> &'a str {
    &s[0..5]
}
```

### Error: Can't Mix Types

```rust
// ❌ ERROR: Different types in Vec
let items = vec![model1, model2];  // What type is this?

// ✓ FIXED: Use trait object
let items: Vec<Box<dyn Model>> = vec![
    Box::new(model1),
    Box::new(model2),
];
```

---

## Performance Notes

| Feature | Cost | Notes |
|---------|------|-------|
| Generics (`impl Trait`) | None | Compiled separately for each type |
| Trait objects (`&dyn`) | Small | One vtable lookup per call |
| Lifetimes | None | Compile-time only, erased at runtime |
| Cloning | Depends | Deep copy, slower for large types |
| References | None | Just pointers, free to borrow |

---

## Quick Decision Tree

### "Should I use generics or trait objects?"

```
┌─ Is the type known at compile time?
│  ├─ YES → Use generics: fn foo<T: Trait>(x: T)
│  └─ NO → Use trait objects: fn foo(x: &dyn Trait)
│
└─ Is performance critical?
   ├─ YES → Use generics (zero-cost abstraction)
   └─ NO → Either works (trait objects simpler)
```

### "Do I need lifetimes?"

```
┌─ Does my struct/function return a reference?
│  ├─ From a parameter? → YES, you need lifetimes
│  └─ Owned value? → NO lifetimes needed
│
└─ Does my struct hold a reference?
   ├─ YES → Add lifetime parameter to struct
   └─ NO → No lifetimes needed
```

---

## Practice Exercises Summary

| Exercise | Focus | Key Concepts |
|----------|-------|--------------|
| e01 | Traits | Definition, impl, Display, static vs dynamic |
| e02 | Generics | Functions, structs, trait bounds |
| e03 | Trait objects | Box<dyn>, Vec<Box<dyn>>, mixed types |
| e04 | Lifetimes | Annotations, elision, structs with refs |
| e05 | Integration | Combine all three, ModelRegistry pattern |

---

## Resources for Impatient Learners

**Just the facts:**
- `trait` = interface
- `impl Trait for Type` = implement interface
- `<T: Trait>` = generic parameter with bounds
- `&dyn Trait` = runtime polymorphism
- `'a` = lifetime parameter
- Everything is checked **at compile time**, not runtime

**Your ML Framework Will Use:**
- Traits for model interface
- Generics for transforms and pipelines
- Trait objects for mixed model collections
- Lifetimes in borrowed data structures

---

## Final Comparison Table

| Concept | Python | Rust |
|---------|--------|------|
| Interface | `abc.ABC` | `trait` |
| Duck typing | Natural | Traits (explicit) |
| Type params | `TypeVar` | `<T>` |
| Generics | `Generic[T]` | `struct<T>`, `fn<T>()` |
| Polymorphism | Always dynamic | Choose static/dynamic |
| Memory | GC or manual | Ownership + borrowing |
| Performance | Overhead | Zero-cost abstractions |
| Compile time | Type hints only | Full type checking |
| Runtime errors | Common | Prevented at compile time |

---

**Remember: Rust catches bugs at compile time that Python would let slip through to production.**
