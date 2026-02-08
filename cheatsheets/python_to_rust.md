# Python to Rust Cheat Sheet for ML Engineers

A quick-reference guide for Python developers transitioning to Rust. Keep this open while coding!

---

## Variables & Types

### Variable Declaration & Mutability

| Concept | Python | Rust |
|---------|--------|------|
| Variable declaration | `x = 5` | `let x = 5;` |
| Mutable variable | `x = 5; x = 10` (implicit) | `let mut x = 5; x = 10;` |
| Type annotation | `x: int = 5` | `let x: i32 = 5;` |
| Constant | `CONSTANT = 100` (convention) | `const CONSTANT: i32 = 100;` |
| Immutable by default | ❌ | ✅ |

### Type Mapping

| Python | Rust | Notes |
|--------|------|-------|
| `int` | `i32`, `i64` | `i64` for 64-bit systems, `isize` for native |
| `float` | `f64`, `f32` | `f64` is default |
| `str` | `String`, `&str` | `String` is owned, `&str` is borrowed |
| `bool` | `bool` | Identical |
| `None` | `Option<T>` | `None` or `Some(value)` |
| `list` | `Vec<T>` | Generic vector |
| `dict` | `HashMap<K, V>` | From `std::collections` |
| `tuple` | `(T1, T2, ...)` | Fixed size, heterogeneous |
| `set` | `HashSet<T>` | From `std::collections` |

### Examples

```rust
// Variable declaration
let x = 5;                    // Type inferred as i32
let y: i64 = 10;             // Explicit type
let mut z = 15;              // Mutable variable
z = 20;                       // OK

// Constants
const MAX_USERS: u32 = 100;
static GLOBAL_VAR: &str = "hello";

// Shadowing (unique to Rust!)
let x = 5;
let x = x + 1;               // Rebinding, different scope
```

---

## Strings

### String Operations

| Operation | Python | Rust |
|-----------|--------|------|
| Create string | `s = "hello"` | `let s = "hello";` (literal `&str`) |
| Owned string | `s = str("hello")` | `let s = String::from("hello");` |
| Concatenation | `s1 + s2` | `format!("{}{}", s1, s2)` or `s1.push_str(&s2)` |
| Formatting | `f"{var}"` or `.format()` | `format!("{}", var)` or `println!("{}",var)` |
| Length | `len(s)` | `s.len()` |
| Slice | `s[1:4]` | `&s[1..4]` |
| Split | `s.split(',')` | `s.split(',')` |
| Join | `','.join(list)` | `list.join(",")` |
| Trim | `s.strip()` | `s.trim()` |
| Contains | `'x' in s` | `s.contains('x')` |
| Replace | `s.replace("a","b")` | `s.replace("a","b")` |
| Uppercase | `s.upper()` | `s.to_uppercase()` |
| Lowercase | `s.lower()` | `s.to_lowercase()` |

### Examples

```python
# Python
s1 = "hello"
s2 = f" {name}"                    # f-string
s3 = s1 + s2
parts = "a,b,c".split(',')
joined = '-'.join(['x', 'y', 'z'])
cleaned = "  hello  ".strip()
upper = "hello".upper()
```

```rust
// Rust
let s1 = "hello";                  // &str (borrowed string literal)
let name = "world";
let s2 = format!(" {}", name);     // String (owned)
let s3 = format!("{}{}", s1, s2);
let parts: Vec<&str> = "a,b,c".split(',').collect();
let joined = ["x", "y", "z"].join("-");
let cleaned = "  hello  ".trim();
let upper = "hello".to_uppercase();

// String mutability
let mut s = String::from("hello");
s.push_str(" world");              // .push_str() for &str
s.push('!');                        // .push() for char
```

### &str vs String

```rust
// &str: String slice (borrowed, immutable, fixed size known at compile time)
let literal = "hello";             // &str by default
let slice = &s[0..3];              // Slice of owned String
fn takes_str(s: &str) { }

// String: Owned string (mutable, heap-allocated, growable)
let mut owned = String::from("hello");
let owned2 = "hello".to_string();
owned.push_str(" world");
fn takes_string(s: String) { }

// Deref coercion: String auto-coerces to &str
fn print_it(s: &str) { println!("{}", s); }
let s = String::from("hello");
print_it(&s);                      // Rust automatically coerces
```

---

## Collections

### Lists / Vectors

```python
# Python
lst = [1, 2, 3]
lst.append(4)
lst.extend([5, 6])
lst[0]                             # Access
lst[1:3]                           # Slice
for item in lst: pass
for i, item in enumerate(lst): pass
result = [x*2 for x in lst if x > 1]
```

```rust
// Rust
let mut vec = vec![1, 2, 3];       // Macro syntax
vec.push(4);                       // Append
vec.extend([5, 6]);
vec[0];                            // Access
&vec[1..3];                        // Slice
for item in vec.iter() { }
for (i, &item) in vec.iter().enumerate() { }
let result: Vec<_> = vec.iter()
    .filter(|&&x| x > 1)
    .map(|&x| x * 2)
    .collect();
```

### Dictionary / HashMap

```python
# Python
d = {"key": "value"}
d = dict(a=1, b=2)
d["key"] = "new_value"
val = d.get("key", default=None)
for k, v in d.items(): pass
for k in d.keys(): pass
for v in d.values(): pass
```

```rust
// Rust
use std::collections::HashMap;

let mut map = HashMap::new();
map.insert("key", "value");
map.insert("a", "1");

if let Some(val) = map.get("key") {
    println!("{}", val);
}

for (k, v) in map.iter() { }
for k in map.keys() { }
for v in map.values() { }

// Or entry API for efficiency:
map.entry("key").or_insert("default");
```

### HashSet

```python
# Python
s = {1, 2, 3}
s.add(4)
s.remove(2)
1 in s
s.union(other)
s.intersection(other)
s.difference(other)
```

```rust
// Rust
use std::collections::HashSet;

let mut set = [1, 2, 3].iter().collect::<HashSet<_>>();
set.insert(4);
set.remove(&2);
set.contains(&1)
set.union(&other)
set.intersection(&other)
set.difference(&other)
```

### Tuples

```python
# Python
t = (1, "hello", 3.14)
a, b, c = t                        # Unpacking
t[0]
```

```rust
// Rust
let t = (1, "hello", 3.14);
let (a, b, c) = t;                // Unpacking
t.0                               // Access by position
```

---

## Control Flow

### if/else

```python
# Python
if x > 0:
    print("positive")
elif x < 0:
    print("negative")
else:
    print("zero")

result = "yes" if x > 0 else "no"  # Ternary
```

```rust
// Rust
if x > 0 {
    println!("positive");
} else if x < 0 {
    println!("negative");
} else {
    println!("zero");
}

// if is an expression!
let result = if x > 0 { "yes" } else { "no" };

// Braces and semicolons matter
let num = if condition { 5 } else { 6 };  // Expression (no ;)
let num = if condition { 5; } else { 6; }; // Statement (with ;) — type mismatch!
```

### Loops

```python
# Python
for i in range(5):
    print(i)                       # 0, 1, 2, 3, 4

for i in range(1, 5):
    print(i)                       # 1, 2, 3, 4

for i in range(0, 10, 2):
    print(i)                       # 0, 2, 4, 6, 8

for item in collection:
    pass

i = 0
while i < 5:
    print(i)
    i += 1
```

```rust
// Rust
for i in 0..5 {
    println!("{}", i);             // 0, 1, 2, 3, 4
}

for i in 1..5 {
    println!("{}", i);             // 1, 2, 3, 4
}

for i in (0..10).step_by(2) {
    println!("{}", i);             // 0, 2, 4, 6, 8
}

for item in collection {           // Takes ownership
    println!("{:?}", item);
}

for item in &collection {          // Borrow
    println!("{:?}", item);
}

for (i, item) in collection.iter().enumerate() {
    println!("{}: {:?}", i, item);
}

let mut i = 0;
while i < 5 {
    println!("{}", i);
    i += 1;
}

// Infinite loop with break/continue
loop {
    if condition { break; }
    if skip { continue; }
}
```

### match vs if/elif

```python
# Python
if status == "pending":
    print("waiting")
elif status == "complete":
    print("done")
else:
    print("unknown")
```

```rust
// Rust (powerful pattern matching!)
match status {
    "pending" => println!("waiting"),
    "complete" => println!("done"),
    _ => println!("unknown"),        // _ is catch-all
}

// match is an expression
let message = match status {
    "pending" => "waiting",
    "complete" => "done",
    _ => "unknown",
};

// Pattern matching with values
match num {
    0 => println!("zero"),
    1..=5 => println!("small"),      // Range inclusive
    6..10 => println!("medium"),
    _ => println!("large"),
}

// Destructuring
match point {
    (0, 0) => println!("origin"),
    (x, 0) => println!("x-axis: {}", x),
    (0, y) => println!("y-axis: {}", y),
    (x, y) => println!("({}, {})", x, y),
}
```

---

## Functions

### Definition & Parameters

```python
# Python
def greet(name):
    return f"Hello, {name}"

def add(a, b=5):                   # Default parameter
    return a + b

def concat(*args):                 # Variable args
    return "".join(args)

def configure(**kwargs):           # Keyword args
    for k, v in kwargs.items(): pass

def multiple_returns():
    return 1, 2, 3
```

```rust
// Rust
fn greet(name: &str) -> String {
    format!("Hello, {}", name)
}

// No default parameters! Use Option or builder pattern
fn add(a: i32, b: Option<i32>) -> i32 {
    a + b.unwrap_or(5)
}

// Variable args: use slice
fn concat(args: &[&str]) -> String {
    args.join("")
}

// Keyword args: use struct or builder pattern
struct Config {
    name: String,
    value: u32,
}

fn configure(config: Config) { }

// Multiple returns: use tuple
fn multiple_returns() -> (i32, i32, i32) {
    (1, 2, 3)
}

// Or destructure at call site
let (a, b, c) = multiple_returns();

// Returning Result for error handling
fn might_fail(x: i32) -> Result<i32, String> {
    if x > 0 {
        Ok(x * 2)
    } else {
        Err("must be positive".to_string())
    }
}
```

### Closures (Lambda)

```python
# Python
square = lambda x: x * 2
result = map(square, [1, 2, 3])
filtered = filter(lambda x: x > 2, [1, 2, 3, 4])
```

```rust
// Rust closures
let square = |x| x * 2;
let result: Vec<_> = [1, 2, 3]
    .iter()
    .map(|x| x * 2)
    .collect();

let filtered: Vec<_> = [1, 2, 3, 4]
    .iter()
    .filter(|&&x| x > 2)
    .map(|&x| x)
    .collect();

// Closure that captures environment
let y = 5;
let add_y = |x| x + y;             // Captures y by value (or borrow)

// Explicit closure type hints
let add: fn(i32, i32) -> i32 = |a, b| a + b;
```

### No Decorators in Rust!

```python
# Python
@decorator
def my_func():
    pass

def my_decorator(func):
    def wrapper(*args, **kwargs):
        print("before")
        result = func(*args, **kwargs)
        print("after")
        return result
    return wrapper
```

```rust
// Rust: Macros are the closest equivalent, but very different
// Decorators are NOT a language feature in Rust
// Instead:
// 1. Use higher-order functions (functions taking functions)
// 2. Use traits and composition
// 3. Use procedural macros (advanced)

// Example: Higher-order function
fn with_logging<F: Fn() -> String>(f: F) -> String {
    println!("before");
    let result = f();
    println!("after");
    result
}

with_logging(|| "result".to_string());

// Example: Trait-based (common pattern)
trait Handler {
    fn handle(&self);
}

struct LoggedHandler<H: Handler> {
    inner: H,
}

impl<H: Handler> Handler for LoggedHandler<H> {
    fn handle(&self) {
        println!("before");
        self.inner.handle();
        println!("after");
    }
}
```

---

## Error Handling

### try/except vs Result

```python
# Python
try:
    result = risky_operation()
    value = int("123")
except ValueError as e:
    print(f"Error: {e}")
except Exception as e:
    print(f"Unexpected: {e}")
finally:
    cleanup()
```

```rust
// Rust: Errors are values (Result<T, E>)
use std::num::ParseIntError;

// Option 1: match on Result
match risky_operation() {
    Ok(result) => println!("Success: {}", result),
    Err(e) => println!("Error: {}", e),
}

// Option 2: ? operator (short-circuit on error)
fn might_fail() -> Result<i32, ParseIntError> {
    let value = "123".parse::<i32>()?;  // Returns early if Err
    Ok(value * 2)
}

// Option 3: if let
if let Ok(value) = "123".parse::<i32>() {
    println!("Parsed: {}", value);
}

// Option 4: unwrap/expect (panics on error)
let value = "123".parse::<i32>().expect("Failed to parse");

// Option 5: unwrap_or with default
let value = "123".parse::<i32>().unwrap_or(0);
```

### Raising Exceptions vs Returning Errors

```python
# Python
def divide(a, b):
    if b == 0:
        raise ValueError("Cannot divide by zero")
    return a / b
```

```rust
// Rust: Return Result
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// Using thiserror crate for custom errors (common pattern)
use thiserror::Error;

#[derive(Error, Debug)]
enum MathError {
    #[error("division by zero")]
    DivideByZero,
}

fn divide_safe(a: f64, b: f64) -> Result<f64, MathError> {
    if b == 0.0 {
        Err(MathError::DivideByZero)
    } else {
        Ok(a / b)
    }
}
```

### Context Managers vs RAII

```python
# Python
with open("file.txt") as f:
    content = f.read()
# File automatically closed
```

```rust
// Rust: Drop trait handles cleanup (RAII = Resource Acquisition Is Initialization)
use std::fs::File;
use std::io::Read;

{
    let mut f = File::open("file.txt")?;
    let mut content = String::new();
    f.read_to_string(&mut content)?;
    // f automatically dropped here, file closed
}

// Or more ergonomic:
let content = std::fs::read_to_string("file.txt")?;
```

---

## Object-Oriented Programming

### Classes vs Structs & impl

```python
# Python
class Dog:
    def __init__(self, name):
        self.name = name

    def bark(self):
        print(f"{self.name} barks!")

    def __str__(self):
        return f"Dog({self.name})"

    def __eq__(self, other):
        return self.name == other.name

dog = Dog("Buddy")
dog.bark()
print(dog)
```

```rust
// Rust: struct + impl blocks
#[derive(Debug, Clone, PartialEq)]
struct Dog {
    name: String,
}

impl Dog {
    // Associated function (like static method)
    fn new(name: String) -> Dog {
        Dog { name }
    }

    // Method (takes &self, &mut self, or self)
    fn bark(&self) {
        println!("{} barks!", self.name);
    }
}

// Display trait (equivalent to __str__)
impl std::fmt::Display for Dog {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Dog({})", self.name)
    }
}

// PartialEq trait (equivalent to __eq__)
// Derived above with #[derive(PartialEq)]

let dog = Dog::new("Buddy".to_string());
dog.bark();
println!("{}", dog);
```

### Properties

```python
# Python
class Circle:
    def __init__(self, radius):
        self._radius = radius

    @property
    def radius(self):
        return self._radius

    @property
    def area(self):
        return 3.14 * self._radius ** 2
```

```rust
// Rust: Just use methods (no property syntax)
struct Circle {
    radius: f64,
}

impl Circle {
    fn radius(&self) -> f64 {
        self.radius
    }

    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

// Use it like: circle.area()  (not circle.area)
```

### Inheritance → Traits (Rust has NO Inheritance!)

```python
# Python
class Animal:
    def speak(self):
        raise NotImplementedError()

class Dog(Animal):
    def speak(self):
        return "Woof!"

class Cat(Animal):
    def speak(self):
        return "Meow!"
```

```rust
// Rust: Use traits for polymorphism
trait Animal {
    fn speak(&self) -> &str;
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) -> &str {
        "Woof!"
    }
}

struct Cat;
impl Animal for Cat {
    fn speak(&self) -> &str {
        "Meow!"
    }
}

// Polymorphism via trait objects
fn make_sound(animal: &dyn Animal) {
    println!("{}", animal.speak());
}

let dog = Dog;
make_sound(&dog);  // Works!
```

### Iterator Protocol

```python
# Python
class Counter:
    def __init__(self, max):
        self.max = max
        self.current = 0

    def __iter__(self):
        return self

    def __next__(self):
        if self.current < self.max:
            self.current += 1
            return self.current
        else:
            raise StopIteration()

for i in Counter(3):
    print(i)
```

```rust
// Rust: Iterator trait
struct Counter {
    max: u32,
    current: u32,
}

impl Counter {
    fn new(max: u32) -> Counter {
        Counter { current: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.max {
            self.current += 1;
            Some(self.current)
        } else {
            None
        }
    }
}

for i in Counter::new(3) {
    println!("{}", i);
}
```

### Trait Bounds & Protocols

```python
# Python
from typing import Protocol

class Drawable(Protocol):
    def draw(self) -> None: ...

def render(obj: Drawable):
    obj.draw()
```

```rust
// Rust: Traits are like protocols
trait Drawable {
    fn draw(&self);
}

fn render<T: Drawable>(obj: &T) {
    obj.draw();
}

// Or with trait objects:
fn render_dyn(obj: &dyn Drawable) {
    obj.draw();
}
```

---

## Common Operations

| Operation | Python | Rust |
|-----------|--------|------|
| Print | `print(x)` | `println!("{}", x)` |
| Length | `len(s)` | `s.len()` |
| Range | `range(5)` | `0..5` or `0..=5` |
| Enumerate | `enumerate(list)` | `.enumerate()` |
| Zip | `zip(a, b)` | `.zip(b)` |
| Map | `.map(func)` | `.map(\|x\| ...)` |
| Filter | `.filter(func)` | `.filter(\|x\| ...)` |
| Sorted | `sorted(list)` | `.sort()` or itertools |
| Sum | `sum(list)` | `.sum()` |
| Any/All | `any(list)` | `.any()` / `.all()` |
| Type check | `isinstance(x, T)` | Pattern matching / traits |

### Common Operations Examples

```python
# Python
lst = [1, 2, 3, 4, 5]
print(len(lst))
print(sum(lst))
print(any(x > 3 for x in lst))
print(all(x > 0 for x in lst))
print(sorted(lst, reverse=True))

for i in range(len(lst)):
    print(i, lst[i])

for i, val in enumerate(lst):
    print(i, val)

result = [x*2 for x in lst if x > 2]
```

```rust
// Rust
let lst = vec![1, 2, 3, 4, 5];
println!("{}", lst.len());
println!("{}", lst.iter().sum::<i32>());
println!("{}", lst.iter().any(|&x| x > 3));
println!("{}", lst.iter().all(|&x| x > 0));

let mut sorted = lst.clone();
sorted.sort_by(|a, b| b.cmp(a));  // Reverse

for (i, &val) in lst.iter().enumerate() {
    println!("{} {}", i, val);
}

let result: Vec<i32> = lst.iter()
    .filter(|&&x| x > 2)
    .map(|&x| x * 2)
    .collect();
```

### Type Checking / Pattern Matching

```python
# Python
if isinstance(x, int):
    print("It's an int")
elif isinstance(x, str):
    print("It's a string")

# Type narrowing (Python 3.10+)
match x:
    case int():
        print("Int")
    case str():
        print("String")
```

```rust
// Rust: Pattern matching on enums
fn process(x: &dyn std::any::Any) {
    if let Some(i) = x.downcast_ref::<i32>() {
        println!("Got i32: {}", i);
    } else if let Some(s) = x.downcast_ref::<String>() {
        println!("Got String: {}", s);
    }
}

// Better: Use enums directly
enum Value {
    Int(i32),
    Text(String),
}

match value {
    Value::Int(i) => println!("Got i32: {}", i),
    Value::Text(s) => println!("Got String: {}", s),
}

// With traits: Use trait objects
trait MyTrait { }
if let Some(obj) = /* ... */ {
    // obj implements MyTrait
}
```

---

## File I/O

### Reading Files

```python
# Python
# Simple read
with open("file.txt") as f:
    content = f.read()

# Read lines
with open("file.txt") as f:
    for line in f:
        print(line.strip())

# Read and parse
with open("file.txt") as f:
    lines = [line.strip() for line in f]
```

```rust
// Rust: Using standard library
use std::fs;
use std::io::{self, BufRead, BufReader};

// Simple read
let content = fs::read_to_string("file.txt")?;

// Read lines
let file = fs::File::open("file.txt")?;
let reader = BufReader::new(file);
for line in reader.lines() {
    let line = line?;
    println!("{}", line);
}

// Read and collect
let lines: Vec<String> = fs::read_to_string("file.txt")?
    .lines()
    .map(|s| s.to_string())
    .collect();
```

### Writing Files

```python
# Python
with open("output.txt", "w") as f:
    f.write("Hello\n")
    f.write("World\n")
```

```rust
// Rust
use std::fs::File;
use std::io::Write;

let mut file = File::create("output.txt")?;
file.write_all(b"Hello\n")?;
file.write_all(b"World\n")?;

// Or simpler:
fs::write("output.txt", "Hello\nWorld\n")?;
```

### Error Handling in File I/O

```python
# Python
try:
    with open("file.txt") as f:
        content = f.read()
except FileNotFoundError:
    print("File not found")
```

```rust
// Rust
use std::fs;
use std::io;

match fs::read_to_string("file.txt") {
    Ok(content) => println!("{}", content),
    Err(e) if e.kind() == io::ErrorKind::NotFound => {
        println!("File not found");
    }
    Err(e) => println!("Error: {}", e),
}

// Or with ? operator in function returning Result
fn read_file() -> io::Result<String> {
    fs::read_to_string("file.txt")
}
```

---

## Concurrency

### Threading

```python
# Python (limited by GIL)
import threading

def worker(name):
    print(f"Worker {name}")

thread = threading.Thread(target=worker, args=("A",))
thread.start()
thread.join()
```

```rust
// Rust: True parallelism, no GIL!
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        println!("Worker A");
    });

    handle.join().unwrap();
}

// Multiple threads
let mut handles = vec![];
for i in 0..4 {
    let handle = thread::spawn(move || {
        println!("Worker {}", i);
    });
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}
```

### Sharing Data Between Threads

```python
# Python
import threading

counter = 0
lock = threading.Lock()

def increment():
    global counter
    with lock:
        counter += 1

threads = [threading.Thread(target=increment) for _ in range(10)]
for t in threads:
    t.start()
for t in threads:
    t.join()
```

```rust
// Rust: Mutex ensures thread safety at compile time
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("{}", *counter.lock().unwrap());
}
```

### Async (Brief Mention)

```python
# Python asyncio
import asyncio

async def fetch_data():
    await asyncio.sleep(1)
    return "data"

async def main():
    result = await fetch_data()
    print(result)

asyncio.run(main())
```

```rust
// Rust: tokio runtime (common choice)
// Requires: tokio = { version = "1", features = ["full"] }

#[tokio::main]
async fn main() {
    let result = fetch_data().await;
    println!("{}", result);
}

async fn fetch_data() -> String {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    "data".to_string()
}
```

### GIL Comparison

| Aspect | Python | Rust |
|--------|--------|------|
| Global Interpreter Lock | ✅ (blocks threads) | ❌ (no GIL) |
| True parallelism | ❌ (CPU-bound) | ✅ |
| Multiprocessing needed | ✅ (for CPU work) | ❌ |
| Thread safety checks | Runtime | **Compile time** |
| Data races | Possible | **Impossible** |

---

## Cargo vs pip

### Package Management

| Task | Python | Rust |
|------|--------|------|
| Install package | `pip install numpy` | `cargo add numpy` (crate) |
| List dependencies | `pip list` | `cargo tree` |
| Lock versions | `requirements.txt` | `Cargo.lock` |
| Specify version | `numpy==1.20.0` | `numpy = "1.20.0"` (in Cargo.toml) |
| Range versions | `numpy>=1.20,<2.0` | `numpy = "1.20"` or `"^1.20"` |
| Virtual env | `venv` / `poetry` | Built-in per project |
| Install from lock | `pip install -r requirements.txt` | `cargo build` |

### Cargo.toml vs requirements.txt

```toml
# Rust: Cargo.toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
numpy = "0.20"

[dev-dependencies]
criterion = "0.3"
```

```txt
# Python: requirements.txt
numpy==1.20.0
pandas>=1.2.0,<2.0
scikit-learn~=0.24
torch==1.9.0
```

### Testing

```python
# Python: pytest
def test_add():
    assert add(2, 2) == 4

def test_divide_by_zero():
    with pytest.raises(ValueError):
        divide(5, 0)

# Run: pytest
```

```rust
// Rust: Built-in testing
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn test_divide_by_zero() {
        // Testing panics
        let result = std::panic::catch_unwind(|| {
            divide(5, 0)
        });
        assert!(result.is_err());
    }
}

// Or use Result:
#[test]
fn test_divide() -> Result<(), String> {
    match divide(5, 0) {
        Err(_) => Ok(()),
        Ok(_) => Err("Should have failed".to_string()),
    }
}

// Run: cargo test
```

### Code Quality Tools

| Tool | Python | Rust |
|------|--------|------|
| Format code | `black` | `cargo fmt` |
| Lint/style | `pylint`, `flake8` | `cargo clippy` |
| Run tests | `pytest` | `cargo test` |
| Build | `python setup.py build` | `cargo build` |
| Release build | `pip install -e .` | `cargo build --release` |
| Type checking | `mypy` | Compiler (built-in) |

### Example Workflow

```bash
# Python
pip install -r requirements.txt
black src/
pylint src/
pytest tests/
python setup.py build

# Rust
cargo add serde tokio          # Add deps
cargo fmt                      # Format
cargo clippy                   # Lint
cargo test                     # Test
cargo build --release          # Build optimized
```

---

## Quick Reference: Rust Keywords You'll Need

| Keyword | Purpose | Example |
|---------|---------|---------|
| `let` | Variable binding | `let x = 5;` |
| `mut` | Mutable binding | `let mut x = 5;` |
| `const` | Compile-time constant | `const MAX: i32 = 100;` |
| `fn` | Function definition | `fn add(a: i32, b: i32) -> i32 { }` |
| `match` | Pattern matching | `match x { 0 => "zero", _ => "other" }` |
| `if`, `else` | Conditionals | `if x > 0 { } else { }` |
| `for`, `while`, `loop` | Loops | `for i in 0..10 { }` |
| `return` | Return early | `return Ok(value);` |
| `impl` | Implementation block | `impl Dog { fn bark(&self) { } }` |
| `trait` | Define interface | `trait Animal { fn speak(&self); }` |
| `struct` | Define struct | `struct Person { name: String }` |
| `enum` | Sum type | `enum Option<T> { Some(T), None }` |
| `pub` | Make public | `pub fn foo() { }` |
| `use` | Import | `use std::collections::HashMap;` |
| `move` | Force ownership | `\|x\| x + y` captures by value with `move` |
| `unsafe` | Unsafe block | `unsafe { /* ... */ }` |

---

## Memory & Ownership (Critical Rust Concept!)

### The Three Rules

```rust
// Rule 1: Each value has ONE owner
let s1 = String::from("hello");
let s2 = s1;                      // Ownership MOVES
println!("{}", s1);               // ERROR! s1 no longer owns s

// Rule 2: Borrowing doesn't take ownership
let s1 = String::from("hello");
let s2 = &s1;                     // Borrow (immutable)
println!("{}", s1);               // OK! s1 still owns

// Rule 3: Only ONE mutable borrow OR many immutable borrows
let mut s = String::from("hello");
let r1 = &s;                      // Immutable borrow
let r2 = &s;                      // Another immutable borrow
// let r3 = &mut s;               // ERROR! Can't have mutable borrow
println!("{}, {}", r1, r2);       // OK

let r3 = &mut s;                  // Mutable borrow (now OK, r1 and r2 not used)
r3.push_str(" world");
```

### Lifetimes (Advanced but Important!)

```rust
// Lifetime annotations tell compiler how long references live
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

struct Article<'a> {
    title: &'a str,               // Reference to str with lifetime 'a
}

impl<'a> Article<'a> {
    fn get_title(&self) -> &'a str {
        self.title
    }
}
```

---

## Tips for Python ML Engineers Transitioning to Rust

1. **Embrace the compiler**: Compile errors feel restrictive at first but catch bugs early
2. **Return `Result`, don't panic**: Use `Result<T, E>` instead of exceptions
3. **Use `Vec` and `HashMap` like `list` and `dict`**: They're the equivalents
4. **Pattern matching is powerful**: Use `match` instead of multiple `if` statements
5. **No GIL = true parallelism**: Threading is cheap and safe
6. **String handling is different**: Learn `&str` (borrowed string slice) vs `String` (owned)
7. **Traits replace inheritance**: Rust has no inheritance; use traits for polymorphism
8. **Ownership takes practice**: Understand move semantics before writing complex code
9. **Use cargo for everything**: Package management, testing, formatting, linting
10. **NumPy→ndarray, PyTorch→tch-rs, scikit-learn→linfa**: Know your ML library equivalents

---

## Common Crates for ML Engineers

| Python | Rust Crate | Notes |
|--------|-----------|-------|
| NumPy | `ndarray` | N-dimensional arrays |
| PyTorch | `tch-rs`, `burn` | Deep learning |
| scikit-learn | `linfa` | Machine learning |
| Pandas | `polars` (recommended) or `dataframe` | DataFrames |
| Requests | `reqwest` | HTTP client |
| JSON | `serde_json` | JSON serialization |
| `datetime` | `chrono` | Date/time |
| `itertools` | `itertools` | Iterator utilities |
| `functools` | Function composition | Use higher-order functions |
| CLI tools | `clap` | Command-line arguments |

---

## Example: Rewriting a Python ML Script in Rust

### Python Version

```python
import json
from typing import List, Dict

def load_data(filename: str) -> List[Dict]:
    with open(filename) as f:
        return json.load(f)

def mean(values: List[float]) -> float:
    return sum(values) / len(values)

def analyze(data: List[Dict]) -> Dict:
    scores = [d["score"] for d in data]
    return {
        "mean": mean(scores),
        "count": len(scores),
        "max": max(scores),
    }

if __name__ == "__main__":
    data = load_data("data.json")
    result = analyze(data)
    print(json.dumps(result, indent=2))
```

### Rust Equivalent

```rust
use std::fs;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Record {
    score: f64,
}

#[derive(Serialize)]
struct Analysis {
    mean: f64,
    count: usize,
    max: f64,
}

fn load_data(filename: &str) -> Result<Vec<Record>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(filename)?;
    let data: Vec<Record> = serde_json::from_str(&content)?;
    Ok(data)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn analyze(data: &[Record]) -> Analysis {
    let scores: Vec<f64> = data.iter().map(|d| d.score).collect();
    let max = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    Analysis {
        mean: mean(&scores),
        count: scores.len(),
        max,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = load_data("data.json")?;
    let result = analyze(&data);
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
```

**Cargo.toml:**
```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

---

## Resources

- **Official Rust Book**: https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **Rustlings**: Interactive Rust learning
- **ndarray docs**: https://docs.rs/ndarray/
- **Standard Library docs**: https://doc.rust-lang.org/std/
- **Crates.io**: https://crates.io/ (Rust package registry)

---

**Last Updated**: 2025
**For**: Python ML Engineers transitioning to Rust
