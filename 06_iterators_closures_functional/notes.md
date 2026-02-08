# Module 06: Iterators, Closures & Functional Patterns

## Overview

This module covers Rust's functional programming capabilities, which are among its most powerful features. Coming from Python, you'll find that Rust's iterator and closure systems are more efficient and more sophisticated than Python's equivalents.

**Why This Matters for ML Engineers:**
- Data transformation pipelines (filtering, mapping, grouping) are core to ML workflows
- Rust's iterators are **zero-cost abstractions** — they compile to the same performance as hand-written loops
- Functional patterns make data processing code more readable and less error-prone
- Python ML engineers already think functionally with list comprehensions; Rust formalizes this

---

## 1. Closures

### What Are Closures?

Closures are **anonymous functions that can capture variables from their enclosing scope**. They're similar to Python's `lambda` and nested functions, but with powerful capture semantics that Rust enforces at compile time.

### Syntax

```rust
// Simple closure: single expression
let add_one = |x| x + 1;

// Closure with explicit type annotations
let add_typed = |x: i32| -> i32 { x + 1 };

// Multi-line closure with explicit block
let expensive_computation = |x| {
    println!("Computing...");
    x * x + 2 * x + 1
};

// No parameters
let get_five = || 5;

// Multiple parameters
let multiply = |x, y| x * y;
```

### Closures vs Python Equivalents

| Python | Rust |
|--------|------|
| `lambda x: x + 1` | `\|x\| x + 1` |
| `def inner(x): return x + 1` | `\|x\| x + 1` or `\|x\| { x + 1 }` |
| Returns the function object | Returns the function object |
| No compile-time capture checking | Compile-time borrow checking |

**Python example:**
```python
def outer():
    y = 10
    f = lambda x: x + y  # Captures y from outer scope
    return f

f = outer()
print(f(5))  # 15
```

**Rust equivalent:**
```rust
fn outer() -> impl Fn(i32) -> i32 {
    let y = 10;
    move |x| x + y  // Captures y; 'move' is required for return
}

let f = outer();
println!("{}", f(5));  // 15
```

### The Three Capture Modes: Fn, FnMut, FnOnce

Rust closures can capture variables in three ways, controlled by how the closure uses the variable:

#### 1. **Fn Trait** — Immutable Borrow

The closure **borrows variables immutably**. Multiple closures can coexist, and the closure can be called multiple times.

```rust
fn main() {
    let x = 5;

    // This closure borrows x immutably
    let print_x = || println!("x is {}", x);

    println!("x is still {}", x);  // x is still accessible
    print_x();  // First call
    print_x();  // Second call
}
```

**When to use:** Reading data, multiple calls needed, value not modified.

#### 2. **FnMut Trait** — Mutable Borrow

The closure **borrows variables mutably**. It can modify captured variables, but only one closure can hold the mutable borrow at a time.

```rust
fn main() {
    let mut sum = 0;

    // This closure borrows sum mutably
    let mut add_to_sum = |x| {
        sum += x;  // Modifying sum
    };

    add_to_sum(5);
    add_to_sum(3);
    println!("sum is {}", sum);  // 8
}
```

**When to use:** Modifying captured state, accumulating values, mutable iteration.

#### 3. **FnOnce Trait** — Owned (Move)

The closure **takes ownership** of captured variables. It can only be called once, because calling it consumes the captured values.

```rust
fn main() {
    let s = String::from("hello");

    // This closure takes ownership of s
    let consume_s = || {
        println!("String is: {}", s);
        s.len()  // s is consumed here (implicitly dropped)
    };

    consume_s();  // First and only call
    // println!("{}", s);  // ERROR: s has been consumed
}
```

**When to use:** Consuming values (particularly non-Copy types), passing ownership, one-time operations.

### Forcing Move Semantics with `move` Keyword

You can force a closure to take ownership using the `move` keyword, even if it only reads the variable:

```rust
fn main() {
    let v = vec![1, 2, 3];

    // Without move: borrows v
    let closure1 = || println!("v: {:?}", v);
    println!("v still here: {:?}", v);  // OK

    // With move: takes ownership of v
    let closure2 = move || println!("v: {:?}", v);
    // println!("v: {:?}", v);  // ERROR: v moved into closure2
    closure2();  // OK
}
```

**Why use `move`?**
- Returning closures from functions
- Spawning threads (closure must be `'static`)
- Storing closures in data structures

### Closures as Function Parameters

Closures work as function parameters using trait bounds:

```rust
// Generic function accepting any closure that implements Fn
fn apply_twice<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x))
}

fn main() {
    let double = |x| x * 2;
    println!("{}", apply_twice(double, 5));  // (5 * 2) * 2 = 20
}
```

**Comparison to Python:**
```python
def apply_twice(f, x):
    return f(f(x))

double = lambda x: x * 2
print(apply_twice(double, 5))  # 20
```

### Returning Closures from Functions

Closures are typically returned using `impl Trait` or trait objects:

```rust
// Using impl Trait (preferred when possible)
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

// Using trait object (Box, for more complex cases)
fn make_adder_dynamic(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}

fn main() {
    let add_five = make_adder(5);
    println!("{}", add_five(10));  // 15
}
```

### Closure Capture Rules

Rust automatically infers which capture mode to use based on how the closure uses its captured variables:

```rust
fn main() {
    let x = 5;
    let mut y = 10;
    let s = String::from("hello");

    // closure1: Fn (only reads x)
    let closure1 = || println!("x: {}", x);

    // closure2: FnMut (modifies y)
    let mut closure2 = || y += 1;

    // closure3: FnOnce (consumes s)
    let closure3 = || {
        println!("String: {}", s);
        // s is consumed implicitly at end
    };

    closure1();  // Can call multiple times
    closure1();

    closure2();  // Can call multiple times
    closure2();

    closure3();  // Can only call once
    // closure3();  // ERROR
}
```

---

## 2. Iterators

### What Are Iterators?

An iterator is a **lazy, composable way to process sequences of data**. Instead of eagerly computing results, iterators defer computation until the final `collect()` or consuming operation.

### The Iterator Trait

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // Provides many default methods like map, filter, etc.
    // ... many more methods
}
```

The core is the `next()` method, which returns `Some(item)` until exhausted, then returns `None`.

### Creating Iterators

#### `iter()` — Borrowing (Immutable)

```rust
let v = vec![1, 2, 3];
let iter = v.iter();  // Borrows v immutably

for x in iter {
    println!("{}", x);  // x is &i32
}

println!("{:?}", v);  // v still accessible
```

#### `iter_mut()` — Borrowing (Mutable)

```rust
let mut v = vec![1, 2, 3];
let iter = v.iter_mut();  // Borrows v mutably

for x in iter {
    *x *= 2;  // Modify through mutable reference
}

println!("{:?}", v);  // [2, 4, 6]
```

#### `into_iter()` — Taking Ownership

```rust
let v = vec![1, 2, 3];
let iter = v.into_iter();  // Takes ownership of v

for x in iter {
    println!("{}", x);  // x is i32 (owned)
}

// println!("{:?}", v);  // ERROR: v has been consumed
```

### Comparison to Python

```python
# Python iterators
v = [1, 2, 3]
iterator = iter(v)  # Returns an iterator
print(next(iterator))  # 1
print(next(iterator))  # 2
print(next(iterator))  # 3
# next(iterator)  # StopIteration

# Or with for loop
for x in v:
    print(x)
```

```rust
// Rust iterators
let v = vec![1, 2, 3];
let mut iterator = v.iter();  // Returns an iterator
println!("{:?}", iterator.next());  // Some(&1)
println!("{:?}", iterator.next());  // Some(&2)
println!("{:?}", iterator.next());  // Some(&3)
println!("{:?}", iterator.next());  // None

// Or with for loop
for x in v.iter() {
    println!("{}", x);
}
```

---

### Iterator Adaptors (Lazy)

Iterator adaptors transform iterators without consuming them. They're lazy — computation only happens when a consuming adaptor is called.

#### `map` — Transform Elements

```rust
let numbers = vec![1, 2, 3];
let doubled: Vec<_> = numbers.iter()
    .map(|x| x * 2)
    .collect();
// [2, 4, 6]
```

**Python equivalent:**
```python
numbers = [1, 2, 3]
doubled = list(map(lambda x: x * 2, numbers))
# or
doubled = [x * 2 for x in numbers]
```

#### `filter` — Keep Matching Elements

```rust
let numbers = vec![1, 2, 3, 4, 5];
let evens: Vec<_> = numbers.iter()
    .filter(|&&x| x % 2 == 0)
    .collect();
// [2, 4]
```

**Python equivalent:**
```python
numbers = [1, 2, 3, 4, 5]
evens = list(filter(lambda x: x % 2 == 0, numbers))
# or
evens = [x for x in numbers if x % 2 == 0]
```

#### `take` — Limit Number of Elements

```rust
let numbers = vec![1, 2, 3, 4, 5];
let first_three: Vec<_> = numbers.iter()
    .take(3)
    .copied()
    .collect();
// [1, 2, 3]
```

#### `skip` — Skip First N Elements

```rust
let numbers = vec![1, 2, 3, 4, 5];
let rest: Vec<_> = numbers.iter()
    .skip(2)
    .copied()
    .collect();
// [3, 4, 5]
```

#### `enumerate` — Get Index and Value

```rust
let words = vec!["hello", "world"];
for (i, word) in words.iter().enumerate() {
    println!("{}: {}", i, word);
}
// 0: hello
// 1: world
```

**Python equivalent:**
```python
words = ["hello", "world"]
for i, word in enumerate(words):
    print(f"{i}: {word}")
```

#### `zip` — Combine Two Iterators

```rust
let a = vec![1, 2, 3];
let b = vec!["a", "b", "c"];
let combined: Vec<_> = a.iter()
    .zip(b.iter())
    .collect();
// [(1, "a"), (2, "b"), (3, "c")]
```

**Python equivalent:**
```python
a = [1, 2, 3]
b = ["a", "b", "c"]
combined = list(zip(a, b))
```

#### `chain` — Concatenate Iterators

```rust
let a = vec![1, 2];
let b = vec![3, 4];
let combined: Vec<_> = a.iter()
    .chain(b.iter())
    .copied()
    .collect();
// [1, 2, 3, 4]
```

#### `flat_map` — Map Then Flatten

```rust
let words = vec!["hello", "world"];
let chars: Vec<_> = words.iter()
    .flat_map(|word| word.chars())
    .collect();
// ['h', 'e', 'l', 'l', 'o', 'w', 'o', 'r', 'l', 'd']
```

**Python equivalent:**
```python
words = ["hello", "world"]
chars = [c for word in words for c in word]
```

#### `peekable` — Look Ahead Without Consuming

```rust
use std::iter::Peekable;

let v = vec![1, 2, 3];
let mut iter = v.iter().peekable();

println!("{:?}", iter.peek());  // Some(&&1)
println!("{:?}", iter.next());  // Some(&1)
```

---

### Consuming Adaptors (Eager)

Consuming adaptors force the iterator to run and produce a final result.

#### `collect` — Gather into Collection

```rust
let numbers = vec![1, 2, 3];

// Into Vec
let v: Vec<_> = numbers.iter().map(|x| x * 2).collect();

// Into HashMap
use std::collections::HashMap;
let hm: HashMap<_, _> = vec![("a", 1), ("b", 2)]
    .into_iter()
    .collect();

// Into String
let s: String = vec!['h', 'e', 'l', 'l', 'o']
    .into_iter()
    .collect();
// "hello"
```

#### `sum` — Add All Elements

```rust
let numbers = vec![1, 2, 3, 4, 5];
let total: i32 = numbers.iter().sum();  // 15
```

#### `fold` — Accumulate a Value

```rust
let numbers = vec![1, 2, 3, 4, 5];
let product = numbers.iter()
    .fold(1, |acc, &x| acc * x);  // 120

let sum = numbers.iter()
    .fold(0, |acc, &x| acc + x);  // 15
```

**Python equivalent:**
```python
from functools import reduce
numbers = [1, 2, 3, 4, 5]
product = reduce(lambda acc, x: acc * x, numbers, 1)
```

#### `any` — Check if Any Element Matches

```rust
let numbers = vec![1, 2, 3, 4, 5];
let has_even = numbers.iter().any(|&x| x % 2 == 0);  // true
```

#### `all` — Check if All Elements Match

```rust
let numbers = vec![2, 4, 6];
let all_even = numbers.iter().all(|&x| x % 2 == 0);  // true
```

#### `find` — Get First Matching Element

```rust
let numbers = vec![1, 2, 3, 4, 5];
let first_even = numbers.iter().find(|&&x| x % 2 == 0);  // Some(&2)
```

#### `position` — Get Index of First Match

```rust
let numbers = vec![1, 2, 3, 4, 5];
let pos = numbers.iter().position(|&x| x % 2 == 0);  // Some(1)
```

#### `count` — Count Elements

```rust
let numbers = vec![1, 2, 3, 4, 5];
let count = numbers.iter().count();  // 5

let even_count = numbers.iter()
    .filter(|&&x| x % 2 == 0)
    .count();  // 2
```

#### `min` / `max` — Find Extremes

```rust
let numbers = vec![3, 1, 4, 1, 5, 9];
println!("{:?}", numbers.iter().min());  // Some(&1)
println!("{:?}", numbers.iter().max());  // Some(&9)
```

---

### Iterator Chaining vs Python List Comprehensions

Rust's chaining is directly analogous to Python's list comprehensions, but more powerful and extensible.

**Python:**
```python
numbers = [1, 2, 3, 4, 5]
result = [x * 2 for x in numbers if x > 1 and x < 5]
# [4, 6, 8]
```

**Rust:**
```rust
let numbers = vec![1, 2, 3, 4, 5];
let result: Vec<_> = numbers.iter()
    .filter(|&&x| x > 1 && x < 5)
    .map(|&x| x * 2)
    .collect();
// [4, 6, 8]
```

**Why Rust's approach is superior:**
1. **Composable:** Add adaptors in any order; the compiler optimizes
2. **Zero-cost:** Compiles to same code as hand-written loop
3. **Extensible:** Implement Iterator for custom types
4. **Lazy:** Only compute what's needed (if you call `take()` or `find()`)

---

### Custom Iterators

You can implement the `Iterator` trait for your own types:

```rust
struct Fibonacci {
    current: u32,
    next: u32,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { current: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let current = self.current;
        self.current = self.next;
        self.next = current + self.next;
        Some(current)
    }
}

fn main() {
    let fibs: Vec<_> = Fibonacci::new()
        .take(6)
        .collect();
    println!("{:?}", fibs);  // [0, 1, 1, 2, 3, 5]
}
```

**Key points:**
- Implement `Iterator` with `type Item` and `fn next()`
- `next()` returns `Option<Item>` — `None` to signal end
- Automatically get all adaptor methods: `map()`, `filter()`, `take()`, etc.
- Can chain custom iterators with built-in adaptors

---

## 3. Functional Patterns in Rust

### Method Chaining

Chaining is the idiomatic Rust way to process data:

```rust
let data = vec![
    ("Alice", 85),
    ("Bob", 92),
    ("Charlie", 78),
    ("Diana", 95),
];

let results: Vec<_> = data.iter()
    .filter(|(_, score)| score >= &80)
    .map(|(name, score)| (name, score * 100 / 100))
    .collect();

for (name, adjusted) in results {
    println!("{}: {}", name, adjusted);
}
```

**Benefits:**
- Clear transformation pipeline
- No intermediate variables
- Compiler optimizes away abstractions

### Zero-Cost Abstractions

Rust's iterators are **zero-cost abstractions** — they compile to the same machine code as hand-written loops:

```rust
// Iterator version
let result: i32 = vec![1, 2, 3, 4, 5].iter()
    .filter(|&&x| x % 2 == 0)
    .map(|&x| x * 2)
    .sum();

// Hand-written loop
let mut result = 0;
for x in vec![1, 2, 3, 4, 5] {
    if x % 2 == 0 {
        result += x * 2;
    }
}
```

Both compile to identical assembly. Choose iterator chains for **readability**; both are equally fast.

### Real-World ML Pipeline Example

Here's a realistic data processing pipeline for ML results:

```rust
#[derive(Debug, Clone)]
struct ExperimentResult {
    model: String,
    accuracy: f64,
    loss: f64,
    epoch: usize,
}

fn main() {
    let results = vec![
        ExperimentResult {
            model: "CNN".into(),
            accuracy: 0.92,
            loss: 0.15,
            epoch: 1,
        },
        ExperimentResult {
            model: "CNN".into(),
            accuracy: 0.95,
            loss: 0.10,
            epoch: 2,
        },
        ExperimentResult {
            model: "RNN".into(),
            accuracy: 0.88,
            loss: 0.20,
            epoch: 1,
        },
        ExperimentResult {
            model: "RNN".into(),
            accuracy: 0.91,
            loss: 0.12,
            epoch: 2,
        },
    ];

    // Filter to good results, group by model, compute averages
    use std::collections::HashMap;

    let good_results: Vec<_> = results.iter()
        .filter(|r| r.accuracy > 0.90)
        .cloned()
        .collect();

    let mut by_model: HashMap<String, Vec<_>> = HashMap::new();
    for result in good_results {
        by_model.entry(result.model).or_insert_with(Vec::new).push(result);
    }

    for (model, model_results) in by_model {
        let avg_accuracy = model_results.iter()
            .map(|r| r.accuracy)
            .sum::<f64>() / model_results.len() as f64;

        let avg_loss = model_results.iter()
            .map(|r| r.loss)
            .sum::<f64>() / model_results.len() as f64;

        println!("{}: accuracy={:.2}, loss={:.2}", model, avg_accuracy, avg_loss);
    }
}
```

---

## Key Takeaways for Python ML Engineers

| Concept | Python | Rust |
|---------|--------|------|
| Anonymous function | `lambda x: x * 2` | `\|x\| x * 2` |
| List comprehension | `[x*2 for x in items if x > 0]` | `items.iter().filter(...).map(...).collect()` |
| Capturing variables | Implicit via closure scope | Three explicit capture modes: Fn, FnMut, FnOnce |
| Iterator protocol | `__iter__()` and `__next__()` | `Iterator` trait with `next()` |
| Lazy evaluation | Limited (generators) | Iterators are lazy by default |
| Performance | Interpreted | Zero-cost abstractions; same as hand-written loops |

---

## Quick Reference

### Closure Capture Modes
- **`Fn`**: Immutable borrow, multiple calls, read-only
- **`FnMut`**: Mutable borrow, multiple calls, can modify state
- **`FnOnce`**: Takes ownership, single call, consumes captured values
- **`move`**: Force ownership transfer even for read-only access

### Iterator Adaptors (Lazy)
- `map()` — transform elements
- `filter()` — keep matching elements
- `take(n)` — take first n elements
- `skip(n)` — skip first n elements
- `enumerate()` — add index
- `zip()` — pair with another iterator
- `chain()` — concatenate iterators
- `flat_map()` — map then flatten

### Consuming Adaptors (Eager)
- `collect()` — gather into collection
- `sum()` — add all elements
- `fold()` — accumulate value
- `any()` — any element matches
- `all()` — all elements match
- `find()` — find first match
- `position()` — find index of first match
- `count()` — count elements
- `min()`, `max()` — find extremes

