# Module 03: Structs, Enums & Pattern Matching

## Overview

After ownership and borrowing, this module introduces the **core data modeling** tools in Rust. Structs and enums are how you build domain-specific types—they're the building blocks of Rust's type system. Pattern matching is Rust's most powerful feature for safe, exhaustive data handling.

**Key insight**: Python allows duck typing; Rust requires you to be explicit about types. This is a strength: the compiler verifies your logic.

---

## Part 1: Structs

### What is a Struct?

A **struct** (structure) is a composite type that groups related data together. Think of it as a lightweight class without methods (initially). In Python, you'd use a class, dataclass, or NamedTuple; in Rust, you use a struct.

```rust
struct Point {
    x: i32,
    y: i32,
}
```

### Defining Structs

#### Named Fields (Most Common)

```rust
struct Person {
    name: String,
    age: u32,
    email: String,
}
```

**Python comparison**:
```python
# Python dataclass (modern approach)
from dataclasses import dataclass

@dataclass
class Person:
    name: str
    age: int
    email: str
```

### Instantiating Structs

```rust
let person = Person {
    name: String::from("Alice"),
    age: 30,
    email: String::from("alice@example.com"),
};
```

**Key difference from Python**: In Rust, you must provide ALL fields (no defaults by default). You can initialize fields in any order:

```rust
let person = Person {
    email: String::from("alice@example.com"),
    age: 30,
    name: String::from("Alice"),
};
```

### Field Init Shorthand

When a variable name matches the field name, use shorthand:

```rust
let name = String::from("Bob");
let age = 25;
let email = String::from("bob@example.com");

// Instead of:
// let person = Person { name: name, age: age, email: email };

// Use:
let person = Person { name, age, email };
```

### Struct Update Syntax (..)

Create a new struct by copying most fields from an existing one:

```rust
let person2 = Person {
    name: String::from("Charlie"),
    ..person  // Copy remaining fields from person
};
```

**What fields were copied?**
- `age: 30` and `email: String::from("alice@example.com")` come from `person`.

**Ownership warning**: If you use `..person` and `person` has owned types (like `String`), the struct becomes partially moved. Best practice: use this for Copy types or when you don't need the original afterward.

### Tuple Structs

A struct without named fields. Useful for lightweight types:

```rust
struct Color(u8, u8, u8);  // RGB
struct Point(f64, f64);     // 2D coordinates

let red = Color(255, 0, 0);
let origin = Point(0.0, 0.0);

// Access by index:
println!("{}", red.0);      // 255
println!("{}", origin.1);   // 0.0
```

**When to use**:
- Wrapping a single type for semantic clarity (like `Millimeters(u32)` vs bare `u32`).
- Multiple values where named fields would be overkill.

**Python comparison**: There's no exact equivalent. You could use `typing.NamedTuple`, but tuple structs are simpler.

### Unit Structs

A struct with no fields. Weird but useful for marker types:

```rust
struct Marker;

let m = Marker;
```

**Use case**: Implementing a trait that requires no state.

---

## Part 2: Methods & Impl Blocks

Methods are functions associated with a struct. They're defined in `impl` blocks.

### Basic Methods

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Method: takes &self (read-only borrow)
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Method: takes &mut self (mutable borrow)
    fn set_width(&mut self, width: u32) {
        self.width = width;
    }

    // Method: takes self (consumes the struct)
    fn into_area(self) -> u32 {
        self.width * self.height
    }
}
```

### The Three Forms of self

| Form | Meaning | Use Case |
|------|---------|----------|
| `&self` | Immutable borrow | Read-only access |
| `&mut self` | Mutable borrow | Modify the struct |
| `self` | Owned (consumed) | Transform or destroy |

**Python comparison**:
```python
class Rectangle:
    def __init__(self, width, height):
        self.width = width
        self.height = height

    def area(self):  # Like &self in Rust
        return self.width * self.height

    def set_width(self, width):  # Like &mut self in Rust
        self.width = width

    # Python doesn't have a direct equivalent to `self` (consumed)
```

### Associated Functions

Functions called on the type (not an instance). Use `::` syntax. Like Python's `@staticmethod` or `@classmethod`:

```rust
impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// Call with ::
let rect = Rectangle::new(10, 20);
let sq = Rectangle::square(5);
```

**Python comparison**:
```python
class Rectangle:
    @staticmethod
    def new(width, height):
        return Rectangle(width, height)

    @classmethod
    def square(cls, size):
        return cls(size, size)
```

### Multiple Impl Blocks

You can have multiple `impl` blocks for the same struct:

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}
```

This is useful for organizing code or adding trait implementations.

---

## Part 3: Derive Macros

Macros auto-generate trait implementations. The `#[derive(...)]` attribute is powerful:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}
```

### Common Derive Macros

| Macro | What it does |
|-------|--------------|
| `Debug` | Enables `println!("{:?}", point)` for debugging |
| `Clone` | Implements `.clone()` for deep copying |
| `Copy` | Makes types implicitly copied (requires `Clone`) |
| `PartialEq` | Enables `==` and `!=` comparisons |
| `Eq` | Full equality (for types with strict equality) |
| `Default` | Generates a default value |
| `Ord, PartialOrd` | Enables `<`, `>`, `<=`, `>=` |

### Example: Debug Trait

Without `#[derive(Debug)]`:
```rust
let point = Point { x: 5, y: 10 };
println!("{:?}", point);  // ERROR: Point doesn't implement Debug
```

With `#[derive(Debug)]`:
```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

let point = Point { x: 5, y: 10 };
println!("{:?}", point);  // Output: Point { x: 5, y: 10 }
println!("{:#?}", point); // Pretty-printed
```

### Clone vs Copy

**Copy**: Automatic, implicit copying (only for stack types).
```rust
#[derive(Copy, Clone)]
struct Point {
    x: i32,
    y: i32,
}

let p1 = Point { x: 0, y: 0 };
let p2 = p1;  // p1 is still usable (copied)
```

**Clone**: Explicit deep copying (can be used for heap types).
```rust
#[derive(Clone)]
struct User {
    name: String,
}

let u1 = User { name: String::from("Alice") };
let u2 = u1.clone();  // Explicit copy (u1 is still usable)
// let u3 = u1;  // ERROR: u1 is moved
```

---

## Part 4: Enums

### What is an Enum?

An **enum** represents a value that can be one of several variants. Rust enums are **vastly more powerful** than Python's `enum` module because each variant can hold data.

```rust
enum Color {
    Red,
    Green,
    Blue,
}

let color = Color::Red;
```

### Variants with Data

This is where Rust enums shine. Each variant can carry different data:

#### Unit Variants
```rust
enum Status {
    Active,
    Inactive,
    Pending,
}
```

#### Tuple Variants
```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

let msg1 = Message::Quit;
let msg2 = Message::Write(String::from("Hello"));
let msg3 = Message::ChangeColor(255, 0, 0);
```

#### Struct Variants
```rust
enum Message {
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor { r: i32, g: i32, b: i32 },
}

let msg = Message::Move { x: 10, y: 20 };
```

### Rust vs Python Enums

**Python**:
```python
from enum import Enum

class Status(Enum):
    ACTIVE = 1
    INACTIVE = 2
    PENDING = 3

status = Status.ACTIVE
# To add data, you'd need to restructure—enums aren't designed for this
```

**Rust**:
```rust
enum TrainingStatus {
    NotStarted,
    InProgress { epoch: u32, loss: f32 },
    Completed { accuracy: f32 },
    Failed { error: String },
}

let status = TrainingStatus::InProgress { epoch: 5, loss: 0.42 };
```

Rust's approach is fundamentally different: enums are **sum types** (type unions), not just labeled integers.

### Methods on Enums

```rust
impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("Quit variant"),
            Message::Move { x, y } => println!("Move to ({}, {})", x, y),
            Message::Write(text) => println!("Text: {}", text),
            Message::ChangeColor(r, g, b) => println!("Color: R={}, G={}, B={}", r, g, b),
        }
    }
}

let msg = Message::Write(String::from("hello"));
msg.call();
```

---

## Part 5: Option<T> — Rust's Null Safety

### The Problem with Null

**Python**: Has `None` for "no value". But it's implicit—any variable can be `None`:

```python
def find_user(users, name):
    for user in users:
        if user.name == name:
            return user
    return None  # Oops, caller might forget to check

result = find_user(users, "Alice")
print(result.email)  # Crashes if None!
```

**Rust**: Uses `Option<T>` to make "maybe a value" explicit in the type:

```rust
fn find_user(users: &[User], name: &str) -> Option<&User> {
    for user in users {
        if user.name == name {
            return Some(user);
        }
    }
    None
}

let result = find_user(&users, "Alice");
// Compiler: "You have an Option, you must handle both Some and None"
```

### Option<T> Definition

```rust
enum Option<T> {
    Some(T),
    None,
}
```

It's a built-in enum! `Some(T)` holds a value, `None` represents absence.

### Using Option<T>

#### Pattern Matching

```rust
let x: Option<i32> = Some(42);

match x {
    Some(value) => println!("The value is: {}", value),
    None => println!("No value"),
}
```

#### Common Methods

**unwrap()** — Get the value or panic (use with care):
```rust
let x = Some(42);
let value = x.unwrap();  // value = 42

let y: Option<i32> = None;
let value = y.unwrap();  // PANIC!
```

**unwrap_or()** — Get the value or a default:
```rust
let x: Option<i32> = None;
let value = x.unwrap_or(0);  // value = 0
```

**map()** — Transform the inner value:
```rust
let x = Some(5);
let y = x.map(|n| n * 2);  // Some(10)

let x: Option<i32> = None;
let y = x.map(|n| n * 2);  // None
```

**and_then()** — Chain operations that return Option:
```rust
fn double_and_check(n: i32) -> Option<i32> {
    if n > 0 {
        Some(n * 2)
    } else {
        None
    }
}

let x = Some(5);
let y = x.and_then(double_and_check);  // Some(10)

let x = Some(-3);
let y = x.and_then(double_and_check);  // None
```

**is_some() / is_none()** — Check without consuming:
```rust
let x = Some(42);
if x.is_some() {
    println!("x has a value");
}
```

### Real-World Example: Safe Division

```rust
fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

let result = safe_divide(10, 2);
match result {
    Some(quotient) => println!("Result: {}", quotient),
    None => println!("Cannot divide by zero"),
}

// Or with unwrap_or:
let quotient = result.unwrap_or(0);
```

---

## Part 6: Pattern Matching

### Match Expressions

A **match** expression is Rust's most powerful construct for handling different cases. Unlike Python's if-elif, match is **exhaustive**—the compiler ensures all cases are handled.

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

**Python equivalent**:
```python
def value_in_cents(coin):
    if coin == Coin.PENNY:
        return 1
    elif coin == Coin.NICKEL:
        return 5
    # ... forgetting a case is easy and silent!
```

### Matching Patterns

#### Destructuring Enums

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn process(msg: Message) {
    match msg {
        Message::Quit => println!("Quit!"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(text) => println!("Text: {}", text),
        Message::ChangeColor(r, g, b) => println!("Color: {} {} {}", r, g, b),
    }
}
```

#### Destructuring Structs

```rust
struct Point {
    x: i32,
    y: i32,
}

let point = Point { x: 10, y: 20 };

match point {
    Point { x, y } => println!("({}, {})", x, y),
}

// With renaming:
match point {
    Point { x: px, y: py } => println!("({}, {})", px, py),
}

// Matching specific values:
match point {
    Point { x: 0, y } => println!("On y-axis: {}", y),
    Point { x, y: 0 } => println!("On x-axis: {}", x),
    Point { x, y } => println!("({}, {})", x, y),
}
```

#### Destructuring Tuples

```rust
let pair = (0, -2);

match pair {
    (0, y) => println!("On y-axis: {}", y),
    (x, 0) => println!("On x-axis: {}", x),
    (x, y) => println!("({}, {})", x, y),
}
```

### Ranges in Patterns

```rust
let x = 5;

match x {
    1..=5 => println!("One to five (inclusive)"),
    6..=10 => println!("Six to ten"),
    _ => println!("Other"),
}

// Or with chars:
match 'a' {
    'a'..='j' => println!("a to j"),
    'k'..='z' => println!("k to z"),
    _ => println!("Other"),
}
```

### The _ Wildcard

Matches anything and ignores the value:

```rust
let x = 5;

match x {
    1 => println!("One"),
    2 => println!("Two"),
    _ => println!("Other"),
}

// Ignore parts of a pattern:
let pair = (1, 2);
match pair {
    (x, _) => println!("First: {}", x),
}
```

### Match Guards

Add an `if` condition to a pattern:

```rust
let x = Some(4);

match x {
    Some(n) if n < 5 => println!("Less than five: {}", n),
    Some(n) => println!("Greater or equal to five: {}", n),
    None => println!("None"),
}

// Real example:
let age = 18;
match age {
    n if n >= 18 => println!("Adult"),
    n if n >= 13 => println!("Teenager"),
    _ => println!("Child"),
}
```

### if let and while let

Shortcuts for matching a single pattern:

#### if let

```rust
let x = Some(3);

// Full match:
match x {
    Some(y) => println!("y = {}", y),
    _ => (),
}

// Shorthand with if let:
if let Some(y) = x {
    println!("y = {}", y);
}

// With else:
if let Some(y) = x {
    println!("y = {}", y);
} else {
    println!("No value");
}
```

**When to use**: When you only care about one variant.

#### while let

Loops while a pattern matches:

```rust
let mut stack = vec![1, 2, 3];

while let Some(top) = stack.pop() {
    println!("Top: {}", top);
}

// Equivalent to:
loop {
    match stack.pop() {
        Some(top) => println!("Top: {}", top),
        None => break,
    }
}
```

### Nested Pattern Matching

```rust
enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}

enum Message {
    ColorChange(Color),
}

let msg = Message::ColorChange(Color::Rgb(255, 0, 0));

match msg {
    Message::ColorChange(Color::Rgb(r, g, b)) => {
        println!("RGB: {} {} {}", r, g, b);
    }
    Message::ColorChange(Color::Hsv(h, s, v)) => {
        println!("HSV: {} {} {}", h, s, v);
    }
}
```

---

## Summary Table: Structs vs Enums

| Aspect | Struct | Enum |
|--------|--------|------|
| **Purpose** | Group related data | Represent one-of-many values |
| **Data** | All fields present | One variant active at a time |
| **Size** | Sum of field sizes | Size of largest variant |
| **Python analog** | dataclass, NamedTuple | Limited (enum module doesn't support data) |
| **Methods** | `impl` blocks | `impl` blocks |
| **Use case** | Model entities | State machines, error handling |

---

## Key Takeaways for Python ML Engineers

1. **Structs** replace classes for data modeling. They're simpler, but require explicit design.

2. **Enums** are powerful abstractions unavailable in Python. Use them for:
   - State machines (training status, pipeline stages)
   - Error handling (success/failure with different data)
   - Type-safe unions

3. **Pattern matching** is exhaustive—the compiler ensures you've handled all cases. This prevents bugs.

4. **Option<T>** makes null/None explicit. No more `AttributeError` surprises.

5. **Derive macros** are conveniences. `#[derive(Debug)]` saves you from writing print functions.

6. **Ownership rules still apply**: When you move data into an enum variant, you lose access to the original binding.

7. **if let / while let** are not shortcuts—they're idioms. Use them for simplicity.

---

## Next Steps

- Build a shape calculator with enums and pattern matching.
- Model an ML training pipeline with enums (NotStarted, InProgress, Completed, Failed).
- Practice destructuring in match arms.
