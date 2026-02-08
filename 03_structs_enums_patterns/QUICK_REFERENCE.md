# Module 03: Quick Reference

## Struct Basics

```rust
// Define a struct
#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}

// Instantiate
let p = Point { x: 5, y: 10 };

// Field shorthand (when variable name matches field)
let x = 5;
let y = 10;
let p = Point { x, y };  // Same as { x: x, y: y }

// Update syntax (..)
let p2 = Point { x: 20, ..p };  // p2.y = 10 (from p), p2.x = 20

// Tuple struct (unnamed fields)
struct Color(u8, u8, u8);
let red = Color(255, 0, 0);
println!("{}", red.0);  // Access by index

// Unit struct (no fields)
struct Marker;
```

## Methods on Structs

```rust
impl Point {
    // Method: takes &self (immutable borrow)
    fn distance_from_origin(&self) -> f64 {
        ((self.x.pow(2) + self.y.pow(2)) as f64).sqrt()
    }

    // Method: takes &mut self (mutable borrow)
    fn translate(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }

    // Method: takes self (consumes the struct)
    fn into_tuple(self) -> (i32, i32) {
        (self.x, self.y)
    }

    // Associated function (like @staticmethod in Python)
    fn origin() -> Point {
        Point { x: 0, y: 0 }
    }
}

// Usage
let p = Point { x: 3, y: 4 };
println!("{}", p.distance_from_origin());  // &self method
let mut p2 = p;
p2.translate(1, 2);                         // &mut self method
let (x, y) = p2.into_tuple();              // self method (p2 is consumed)
let origin = Point::origin();               // Associated function
```

## Derive Macros (Common)

```rust
#[derive(Debug)]      // Enables println!("{:?}", value)
#[derive(Clone)]      // Enables .clone() for deep copying
#[derive(Copy)]       // Implicit copying (requires Clone; stack-only types)
#[derive(PartialEq)]  // Enables == and !=
#[derive(Eq)]         // Full equality (no floating point)
#[derive(Default)]    // Generates default values
#[derive(PartialOrd)] // Enables <, >, <=, >=
#[derive(Ord)]        // Total ordering
```

## Enums

```rust
// Basic enum
enum Status {
    Active,
    Inactive,
}

// Enum with data
enum Message {
    Quit,                                    // Unit variant
    Move { x: i32, y: i32 },               // Struct-like variant
    Write(String),                          // Tuple variant
    ChangeColor(u8, u8, u8),               // Tuple with 3 fields
}

// Usage
let m1 = Message::Quit;
let m2 = Message::Write(String::from("hello"));
let m3 = Message::Move { x: 10, y: 20 };

// Method on enum
impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("Quit"),
            Message::Write(text) => println!("Write: {}", text),
            Message::Move { x, y } => println!("Move to ({}, {})", x, y),
            Message::ChangeColor(r, g, b) => println!("Color: {} {} {}", r, g, b),
        }
    }
}
```

## Option<T>

```rust
// Option is built-in
enum Option<T> {
    Some(T),
    None,
}

// Pattern matching
let x = Some(5);
match x {
    Some(value) => println!("Value: {}", value),
    None => println!("No value"),
}

// Common methods
let x = Some(5);
x.unwrap();                    // Returns 5, panics if None
x.unwrap_or(0);               // Returns 5, or 0 if None
x.map(|n| n * 2);             // Some(10), or None
x.and_then(|n| Some(n / 2));  // Chains Option operations
x.is_some();                   // Returns true
x.is_none();                   // Returns false

// Real example: safe division
fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

match safe_divide(10, 2) {
    Some(result) => println!("Result: {}", result),
    None => println!("Cannot divide by zero"),
}
```

## Pattern Matching

```rust
// Basic match (exhaustive)
match value {
    pattern1 => { /* code */ },
    pattern2 => { /* code */ },
    _ => { /* default case */ },  // _ matches anything
}

// Matching enums with destructuring
match message {
    Message::Quit => println!("Quit"),
    Message::Move { x, y } => println!("({}, {})", x, y),
    Message::Write(text) => println!("{}", text),
    Message::ChangeColor(r, g, b) => println!("RGB: {} {} {}", r, g, b),
}

// Matching structs
match point {
    Point { x: 0, y: 0 } => println!("Origin"),
    Point { x: 0, y } => println!("Y-axis: {}", y),
    Point { x, y: 0 } => println!("X-axis: {}", x),
    Point { x, y } => println!("({}, {})", x, y),
}

// Match guards (if conditions)
match value {
    n if n < 0 => println!("Negative: {}", n),
    n if n == 0 => println!("Zero"),
    n if n > 100 => println!("Large: {}", n),
    _ => println!("Other"),
}

// Ranges
match number {
    1..=5 => println!("One to five"),
    6..=10 => println!("Six to ten"),
    _ => println!("Other"),
}

// Nested patterns
match message {
    Message::Move { x, y } if x > 0 && y > 0 => println!("First quadrant"),
    Message::Move { x, y } if x < 0 && y > 0 => println!("Second quadrant"),
    _ => println!("Other"),
}
```

## if let and while let

```rust
// if let: match only one pattern
let x = Some(3);
if let Some(y) = x {
    println!("y = {}", y);  // Prints: y = 3
}

// if let with else
if let Some(y) = x {
    println!("Some: {}", y);
} else {
    println!("None");
}

// while let: loop while pattern matches
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("Top: {}", top);
}
```

## Python vs Rust: Quick Comparisons

### Dataclass vs Struct

**Python:**
```python
from dataclasses import dataclass

@dataclass
class Point:
    x: int
    y: int
```

**Rust:**
```rust
struct Point {
    x: i32,
    y: i32,
}
```

### Enum

**Python (limited):**
```python
from enum import Enum

class Status(Enum):
    ACTIVE = 1
    INACTIVE = 2

status = Status.ACTIVE  # Can only be an integer
```

**Rust (powerful):**
```rust
enum Status {
    Active,
    InProgress { epoch: u32, loss: f32 },
    Failed { error: String },
}

let status = Status::InProgress { epoch: 5, loss: 0.42 };
```

### None Handling

**Python (implicit):**
```python
def find_user(users, name):
    for user in users:
        if user.name == name:
            return user
    return None  # Caller might forget to check!

result = find_user(users, "Alice")
print(result.email)  # Might crash!
```

**Rust (explicit):**
```rust
fn find_user(users: &[User], name: &str) -> Option<&User> {
    // ...
}

match find_user(&users, "Alice") {
    Some(user) => println!("{}", user.email),
    None => println!("Not found"),  // Compiler enforces this!
}
```

## Common Patterns (Rust Idioms)

### Creating Default Instances

```rust
// Using associated functions
let p = Point::new(0, 0);

// Using Default derive
#[derive(Default)]
struct Point { x: i32, y: i32 }

let p = Point::default();  // Creates Point { x: 0, y: 0 }
```

### Building Complex Enums

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}

// Like Python: either success or failure, but type-safe
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

match divide(10, 2) {
    Ok(result) => println!("Result: {}", result),
    Err(error) => println!("Error: {}", error),
}
```

### Chaining Option Methods

```rust
let numbers = vec![Some(1), Some(2), None, Some(4)];

// Python-like: filter and map
let doubled: Vec<Option<i32>> = numbers
    .iter()
    .map(|n| n.map(|x| x * 2))
    .collect();
```

## Common Mistakes

| Mistake | Fix |
|---------|-----|
| Forgetting to match all arms | Compiler error—add `_` arm or handle all cases |
| Using `.unwrap()` without checking | Use `.unwrap_or()` or pattern matching |
| Moving value into enum then using it | Clone the value first if you need both |
| Forgetting that `Copy` types aren't moved | Use `#[derive(Copy, Clone)]` for small types |
| Not destructuring in match | Match `Message::Write(text)` not just `Message::Write` |

## Module Progression Map

```
Structs (organize data)
    ↓
Impl & Methods (add behavior)
    ↓
Derive Macros (reduce boilerplate)
    ↓
Enums (represent state)
    ↓
Option<T> (type-safe null)
    ↓
Pattern Matching (safe exhaustive handling)
    ↓
Complex Systems (state machines, pipelines)
```

---

**Pro Tip**: When in doubt, let the compiler guide you. Rust's error messages are surprisingly helpful!
