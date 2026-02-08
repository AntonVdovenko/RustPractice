# Module 04: Error Handling & Collections

## Overview
This module covers Rust's approach to error handling (which differs fundamentally from Python) and the core collection types essential for any program. As an ML engineer, you'll use these extensively for data processing pipelines.

---

## Part 1: Error Handling Philosophy

### The Rust Difference: No Exceptions

**Python:** Uses try/except with exceptions
```python
try:
    result = risky_operation()
except ValueError as e:
    print(f"Error: {e}")
```

**Rust:** No exceptions. Errors are values.
- Errors are *explicit* in the type system
- You can't accidentally ignore errors
- Recovery strategies are written in the code, not by exception handlers

### Error Categories

#### Recoverable Errors: `Result<T, E>`
Operations that might fail but can be handled:
- Parsing invalid input
- File not found
- Network timeout
- Division by zero (when validating user input)

**Type signature:**
```rust
enum Result<T, E> {
    Ok(T),      // Success with value of type T
    Err(E),     // Failure with error of type E
}
```

Example: Parsing a string to an integer
```rust
fn parse_score(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.parse()  // Returns Result<i32, ParseIntError>
}
```

#### Unrecoverable Errors: `panic!`
Errors from which you cannot recover:
- Invalid program state (e.g., index out of bounds)
- Logic errors
- Impossible conditions

**When to panic:**
- Internal invariants are violated
- Debug assertions
- During development when you need fast-fail

**When NOT to panic:**
- Reading user input (use Result)
- Network operations (use Result)
- File operations (use Result)

```rust
if score < 0 || score > 100 {
    panic!("Score must be 0-100, got {}", score);
}
```

---

## Part 2: Working with Result<T, E>

### Basic Pattern Matching

```rust
match parse_score("42") {
    Ok(score) => println!("Valid score: {}", score),
    Err(e) => println!("Failed to parse: {}", e),
}
```

### Quick Access Methods

#### `unwrap()` - Panic if Error
```rust
let score = parse_score("42").unwrap();  // Returns 42
// If Err, panics with a generic message
```

#### `expect(msg)` - Panic with Custom Message
```rust
let score = parse_score("42").expect("Score must be a valid number");
```

#### `unwrap_or(default)` - Provide Default
```rust
let score = parse_score("invalid").unwrap_or(0);  // Returns 0
```

#### `unwrap_or_else(closure)` - Custom Default Logic
```rust
let score = parse_score("invalid").unwrap_or_else(|err| {
    eprintln!("Parse error: {}", err);
    0
});
```

### The `?` Operator - Error Propagation

**The power tool for error handling.** Automatically propagates errors up the call stack.

```rust
fn read_and_parse_age(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;  // ? propagates if Err
    let age = content.trim().parse()?;              // ? propagates if Err
    Ok(age)
}
```

This is equivalent to:
```rust
fn read_and_parse_age(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => return Err(e.into()),
    };
    let age = match content.trim().parse() {
        Ok(a) => a,
        Err(e) => return Err(e.into()),
    };
    Ok(age)
}
```

**Comparison to Python:**
- Python: `raise` halts execution and unwinds the stack
- Rust `?`: Returns early from the current function with the error
- Both propagate the error up, but Rust makes it explicit at the call site

### Transforming Results

#### `map()` - Transform the Success Value
```rust
let scores = vec!["10", "20", "invalid"];
let parsed: Vec<Result<i32, _>> = scores
    .iter()
    .map(|s| s.parse::<i32>())
    .collect();
// [Ok(10), Ok(20), Err(...)]
```

#### `and_then()` - Chain Operations That Return Results
```rust
fn multiply_by_2(n: i32) -> Result<i32, String> {
    Ok(n * 2)
}

fn divide_by_3(n: i32) -> Result<i32, String> {
    if n % 3 == 0 {
        Ok(n / 3)
    } else {
        Err("Not divisible by 3".to_string())
    }
}

let result = parse_score("12")
    .and_then(multiply_by_2)  // Ok(24)
    .and_then(divide_by_3);    // Ok(8)
```

#### `map_err()` - Transform the Error
```rust
let result = parse_score("invalid")
    .map_err(|e| format!("Parse failed: {}", e));
// Err("Parse failed: invalid digit found in string")
```

#### `or_else()` - Provide an Alternative Result
```rust
let result = parse_score("invalid")
    .or_else(|_| parse_score("42"));
// Ok(42) - uses fallback if first fails
```

---

## Part 3: Custom Error Types

For production code, create types that implement `std::error::Error`.

### Simple String Error
```rust
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}
```

### Custom Struct Error
```rust
use std::fmt;
use std::error::Error;

#[derive(Debug)]
struct ParseScoreError {
    input: String,
    reason: String,
}

impl fmt::Display for ParseScoreError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Failed to parse '{}': {}", self.input, self.reason)
    }
}

impl Error for ParseScoreError {}

fn parse_score(s: &str) -> Result<i32, ParseScoreError> {
    s.parse().map_err(|_| ParseScoreError {
        input: s.to_string(),
        reason: "not a valid integer".to_string(),
    })
}
```

### Implementing `From` for Automatic Conversion
```rust
impl From<std::num::ParseIntError> for ParseScoreError {
    fn from(err: std::num::ParseIntError) -> Self {
        ParseScoreError {
            input: String::new(),
            reason: err.to_string(),
        }
    }
}

// Now `.parse()` errors automatically convert:
fn parse_score(s: &str) -> Result<i32, ParseScoreError> {
    s.parse()  // Automatically converts ParseIntError to ParseScoreError
}
```

---

## Part 4: Collections

### Vec<T> - Dynamic Arrays

**Like Python's list:** Ordered, growable, heap-allocated.

#### Creation
```rust
let mut scores = Vec::new();
let scores = vec![10, 20, 30];      // Macro syntax
let scores: Vec<i32> = Vec::new();  // Type annotation
```

#### Basic Operations
```rust
let mut v = vec![1, 2, 3];
v.push(4);           // Add to end: [1, 2, 3, 4]
v.pop();             // Remove from end: Returns Option
let first = v[0];    // Index access (panics if out of bounds)
let first = v.get(0);  // Safe access: Returns Option<&T>
```

#### Iteration
```rust
let v = vec![1, 2, 3];

// Immutable borrow
for n in &v {
    println!("{}", n);
}

// Mutable borrow
for n in &mut v {
    *n *= 2;  // Dereference and modify
}

// Take ownership
for n in v {
    println!("{}", n);
}
```

#### Filtering and Mapping
```rust
let scores = vec![45, 87, 92, 60, 78];

let passed = scores
    .iter()
    .filter(|&score| score >= 70)
    .collect::<Vec<_>>();
// [87, 92, 78]

let doubled: Vec<i32> = scores
    .iter()
    .map(|s| s * 2)
    .collect();
// [90, 174, 184, 120, 156]
```

#### Slicing
```rust
let v = vec![1, 2, 3, 4, 5];
let slice = &v[1..3];  // [2, 3]
```

#### Deduplication and Sorting
```rust
let mut v = vec![3, 1, 2, 1, 3];
v.sort();              // [1, 1, 2, 3, 3]
v.dedup();             // [1, 2, 3]

let v = vec![3, 1, 2, 1, 3];
let unique: Vec<i32> = v.into_iter().collect::<std::collections::HashSet<_>>().into_iter().collect();
```

### String - Text Data

**Important:** Rust `String` is NOT a `Vec<char>`. It's UTF-8 encoded bytes.

#### String vs &str
```rust
let s1: String = String::from("Hello");     // Owned
let s2: &str = "Hello";                     // String slice (borrowed)
let s3 = s1.as_str();                       // Convert owned to slice
```

#### Building Strings
```rust
let mut s = String::new();
s.push_str("Hello");
s.push(' ');
s.push_str("World");

// format! macro (like Python's f-strings)
let name = "Alice";
let s = format!("Hello, {}!", name);

// Concatenation with +
let s1 = String::from("Hello");
let s2 = " World";
let s3 = s1 + s2;  // s1 moved, s2 borrowed
```

#### Iterating Over Characters
```rust
let s = "Hello";
for c in s.chars() {
    println!("{}", c);  // H, e, l, l, o
}

// Bytes (for UTF-8 analysis)
for b in s.bytes() {
    println!("{}", b);  // 72, 101, 108, 108, 111
}
```

#### String Methods
```rust
let s = "  hello world  ";
s.trim();                       // "hello world"
s.split(' ');                   // Iterator: ["", "", "hello", "world", "", ""]
s.replace("hello", "hi");       // "  hi world  "
s.contains("hello");            // true
s.starts_with("  ");            // true
"a,b,c".split(',');             // ["a", "b", "c"]
```

### HashMap<K, V> - Key-Value Maps

**Like Python's dict.**

#### Creation and Insertion
```rust
use std::collections::HashMap;

let mut map = HashMap::new();
map.insert("Alice", 95);
map.insert("Bob", 78);

let scores = [("Alice", 95), ("Bob", 78)].iter().cloned().collect::<HashMap<_, _>>();
```

#### Access
```rust
if let Some(score) = map.get("Alice") {
    println!("Alice's score: {}", score);
}

map.entry("Charlie").or_insert(0);  // Insert if missing
```

#### Iteration
```rust
for (name, score) in &map {
    println!("{}: {}", name, score);
}

for name in map.keys() {}
for score in map.values() {}
```

#### Entry API (Efficient for Multiple Operations)
```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
let entry = scores.entry("Alice").or_insert(0);
*entry += 10;

// Simpler: increment a counter
scores.entry("Bob").and_modify(|s| *s += 5).or_insert(5);
```

### BTreeMap - Ordered Map
Like HashMap but maintains sorted order by key. Slower for lookups but supports range queries.

```rust
use std::collections::BTreeMap;

let mut map = BTreeMap::new();
map.insert(3, "three");
map.insert(1, "one");
// Iteration: 1 -> "one", 3 -> "three"
```

### HashSet<T> - Unique Values
```rust
use std::collections::HashSet;

let mut set = HashSet::new();
set.insert("apple");
set.insert("apple");  // Duplicate, not inserted
println!("{}", set.len());  // 1

let set: HashSet<_> = vec![1, 2, 2, 3].into_iter().collect();
// {1, 2, 3}
```

### VecDeque<T> - Double-Ended Queue
Efficient push/pop on both ends.

```rust
use std::collections::VecDeque;

let mut q = VecDeque::new();
q.push_back(1);
q.push_front(0);      // [0, 1]
q.pop_back();         // [0]
```

---

## Part 5: Practical Examples for Data Processing

### Example 1: Parsing CSV-like Data with Error Handling

```rust
use std::collections::HashMap;

#[derive(Debug)]
struct Record {
    name: String,
    score: i32,
}

fn parse_record(line: &str) -> Result<Record, String> {
    let parts: Vec<&str> = line.split(',').collect();

    if parts.len() != 2 {
        return Err(format!("Expected 2 fields, got {}", parts.len()));
    }

    let score = parts[1]
        .trim()
        .parse::<i32>()
        .map_err(|e| format!("Invalid score: {}", e))?;

    Ok(Record {
        name: parts[0].trim().to_string(),
        score,
    })
}

fn parse_records(lines: &[&str]) -> Result<Vec<Record>, String> {
    lines
        .iter()
        .map(|line| parse_record(line))
        .collect()  // Stops at first error
}
```

### Example 2: Aggregating Statistics

```rust
fn compute_stats(scores: &[i32]) -> Result<(f64, i32, i32), String> {
    if scores.is_empty() {
        return Err("No scores provided".to_string());
    }

    let sum: i32 = scores.iter().sum();
    let mean = sum as f64 / scores.len() as f64;
    let max = *scores.iter().max().unwrap();
    let min = *scores.iter().min().unwrap();

    Ok((mean, min, max))
}
```

### Example 3: Grouping Data

```rust
fn group_by_name(records: &[Record]) -> HashMap<String, Vec<i32>> {
    let mut groups = HashMap::new();

    for record in records {
        groups
            .entry(record.name.clone())
            .or_insert_with(Vec::new)
            .push(record.score);
    }

    groups
}
```

---

## Part 6: Decision Tree

### When to Use What?

**Error handling:**
- **Result<T, E>**: User input, I/O, parsing, network - anything that might fail
- **panic!**: Internal bugs, impossible states, during development
- **unwrap()**: Never in production code; only during prototyping
- **?**: Always in functions that return Result

**Collections:**
- **Vec<T>**: Ordered sequence, insertion order matters
- **HashMap<K, V>**: Key-value lookups, no ordering needed
- **BTreeMap<K, V>**: Key-value lookups, want sorted order
- **HashSet<T>**: Membership testing, uniqueness
- **VecDeque<T>**: Queue-like access (both ends)

---

## Summary for ML Engineers

As an ML engineer transitioning from Python:

| Python | Rust | Key Difference |
|--------|------|---|
| try/except | Result + ? | Errors are explicit in types |
| list | Vec<T> | Same semantic, but generic/typed |
| dict | HashMap<K, V> | Same semantic, but generic/typed |
| set | HashSet<T> | Same semantic, but generic/typed |
| raise | Err(e) or panic! | No exceptions; errors are values |
| list comprehension | .iter().map().collect() | Iterator chains instead |

The biggest mindshift: **In Rust, you can't ignore errors.** The compiler forces you to handle them, which makes code more robust.
