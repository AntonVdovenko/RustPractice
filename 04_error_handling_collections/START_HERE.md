# Module 04: Error Handling & Collections - START HERE

## Welcome!

This is **Module 04** of the comprehensive Rust learning curriculum designed specifically for **Python ML Engineers learning Rust**.

You're about to master two critical Rust concepts:
1. **Error Handling** - Rust's revolutionary approach to handling errors (no exceptions!)
2. **Collections** - The fundamental data structures you'll use constantly

### Time Commitment
**4-5 hours of active learning** (spread over 5 days recommended)

---

## Quick Navigation

### First Time? Read These in Order:

1. **THIS FILE** (you're reading it) - 2 minutes
2. **[README.md](README.md)** - Quick reference guide - 5 minutes
3. **[notes.md](notes.md)** - Comprehensive teaching material - 30 minutes
4. Start **Exercise e01** - 20 minutes

### Returning? Jump to:
- **[exercises/](exercises/)** folder to continue practice
- **[solutions/](solutions/)** folder to check your work
- **[INDEX.md](INDEX.md)** for complete overview

---

## What You'll Learn

### Error Handling (NOT like Python!)

In Python, you do this:
```python
try:
    score = int(user_input)
except ValueError as e:
    print(f"Error: {e}")
```

In Rust, you do this:
```rust
fn parse_score(s: &str) -> Result<i32, String> {
    s.parse()
        .map_err(|_| "Invalid score".to_string())
}

match parse_score("42") {
    Ok(score) => println!("Score: {}", score),
    Err(e) => println!("Error: {}", e),
}
```

**Why?** Rust forces you to handle errors at compile time. You can't accidentally ignore them.

### Collections (Like Python, But Type-Safe)

| Python | Rust | What's Different |
|--------|------|---|
| `list` | `Vec<T>` | Must contain same type |
| `dict` | `HashMap<K, V>` | Keys and values must be consistent type |
| `set` | `HashSet<T>` | Similar semantics, different performance |

---

## The 5 Exercises

### Exercise 01: Result<T, E> Basics
**Duration:** 15-20 minutes | **Difficulty:** Beginner

Learn the fundamental error handling pattern in Rust.

```rust
fn parse_score(s: &str) -> Result<i32, String> {
    // Implement this!
}
```

**Topics:**
- Result enum: Ok(T) and Err(E)
- unwrap(), expect(), unwrap_or()
- The ? operator (super important!)
- Chaining with and_then()

**[Start Exercise 01](exercises/e01_result.rs)**

---

### Exercise 02: Custom Error Types
**Duration:** 20-25 minutes | **Difficulty:** Intermediate

Create your own error type like a professional.

```rust
#[derive(Debug)]
struct ScoreParseError {
    input: String,
    reason: String,
}

impl Display for ScoreParseError { ... }
impl Error for ScoreParseError { ... }
```

**Topics:**
- Defining custom error structs
- Implementing Display and Error traits
- Automatic error conversion with From
- Using ? with custom errors

**[Start Exercise 02](exercises/e02_error_handling.rs)**

---

### Exercise 03: Vector Operations
**Duration:** 25-30 minutes | **Difficulty:** Intermediate

Master Vec<T> - the list of Rust.

```rust
let scores = vec![45, 87, 92, 60, 78];
let passed = scores.iter()
    .filter(|&s| s >= 70)
    .map(|s| s * 2)
    .collect::<Vec<_>>();
```

**Topics:**
- Creating and indexing vectors
- Iterating with .iter()
- Filtering, mapping, collecting
- Sorting and deduplication
- Finding min/max
- String operations

**[Start Exercise 03](exercises/e03_vectors.rs)**

---

### Exercise 04: HashMap Patterns
**Duration:** 30-35 minutes | **Difficulty:** Intermediate

Master HashMap<K, V> - the dictionary of Rust.

```rust
let mut frequencies = HashMap::new();
for word in text.split_whitespace() {
    *frequencies.entry(word).or_insert(0) += 1;
}
```

**Topics:**
- Creating and inserting into HashMaps
- The entry() API (super efficient!)
- Grouping data
- Counting frequencies
- Merging maps
- Finding keys with specific values

**[Start Exercise 04](exercises/e04_hashmaps.rs)**

---

### Exercise 05: Data Pipeline (ML-Relevant!)
**Duration:** 45-60 minutes | **Difficulty:** Advanced

Build a real data processing pipeline like you'd use in ML work.

```
Raw CSV Data → Parse with Errors → Compute Statistics → Group by Name → Report
```

**Real-world example:**
```
"Alice,92.5"
"Bob,78.0"
"Alice,88.5"
"Charlie,95.0"
...
```

Compute: per-person stats, group means, top scores, error handling

**Topics:**
- Complete error handling with context
- CSV parsing
- Statistics computation (mean, min, max)
- Data grouping and aggregation
- Report generation
- Real ML-like workflow

**[Start Exercise 05](exercises/e05_data_pipeline.rs)**

---

## Recommended Learning Path

### Option A: Structured (Recommended for Beginners)

**Day 1 (1.5 hours):**
1. Read: notes.md - Error Handling Philosophy (15 mins)
2. Read: notes.md - Result<T, E> sections (15 mins)
3. Do: Exercise e01_result.rs (30 mins)
4. Review: solutions/e01_result.rs (15 mins)

**Day 2 (1 hour):**
1. Do: Exercise e02_error_handling.rs (30 mins)
2. Review: solutions/e02_error_handling.rs (15 mins)
3. Read: notes.md - Custom Error Types (15 mins)

**Day 3 (1 hour):**
1. Read: notes.md - Collections section (15 mins)
2. Do: Exercise e03_vectors.rs (30 mins)
3. Review: solutions/e03_vectors.rs (15 mins)

**Day 4 (1 hour):**
1. Read: notes.md - HashMap section (10 mins)
2. Do: Exercise e04_hashmaps.rs (30 mins)
3. Review: solutions/e04_hashmaps.rs (15 mins)

**Day 5 (1 hour):**
1. Read: notes.md - Practical Examples (10 mins)
2. Do: Exercise e05_data_pipeline.rs (40 mins)
3. Review: solutions/e05_data_pipeline.rs (10 mins)

### Option B: Fast-Track (Experienced Programmers)

1. Skim: notes.md (30 mins)
2. Do all exercises e01-e05 (120 mins)
3. Compare with solutions (30 mins)

---

## Key Concepts You'll Master

### Error Handling: The Three Tools

```rust
// Tool 1: Result for recoverable errors
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// Tool 2: panic! for unrecoverable errors
if invalid_state {
    panic!("Impossible state reached!");
}

// Tool 3: ? operator for error propagation
fn read_and_parse(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;  // ? returns early if Err
    let num = content.trim().parse()?;
    Ok(num)
}
```

### Collections: The Three Main Types

```rust
use std::collections::HashMap;

// Vec<T> - Ordered, growable sequence
let mut numbers = vec![1, 2, 3];
numbers.push(4);  // [1, 2, 3, 4]
numbers.iter().filter(|n| **n > 2).collect::<Vec<_>>();

// String - UTF-8 text
let mut text = String::from("Hello");
text.push_str(" World");
text.split_whitespace();

// HashMap<K, V> - Key-value pairs
let mut map = HashMap::new();
map.insert("Alice", 95);
map.get("Alice");
map.entry("Bob").or_insert(0);
```

---

## Testing Your Work

After completing each exercise, compile and run it:

```bash
# Test exercise
rustc exercises/e01_result.rs && ./e01_result

# Compare with solution
rustc solutions/e01_result.rs && ./e01_result
```

You should see output like:
```
=== Exercise 01: Result<T, E> ===

Testing parse_score:
  '42': Ok(42)
  '150': Err("Score 150 is outside range 0-100")
  'invalid': Err("'invalid' is not a valid integer")
```

**No panics = Success!**

---

## Common Questions

### "Why no exceptions in Rust?"
Because they're slow and encourage ignoring errors. Rust forces you to handle them at compile time.

### "What's the ? operator?"
It's Rust's way of saying "if this is an error, return it immediately from the current function." Like a smart early return.

### "Do I have to use Result everywhere?"
No! Use Result for things that might fail (user input, file I/O). Use panic! only for impossible conditions.

### "Which collection should I use?"
- **Vec<T>**: Ordered list, want to iterate in order
- **HashMap<K, V>**: Need fast lookups by key
- **HashSet<T>**: Just need uniqueness checking
- **String**: Text/UTF-8 data

---

## Important: Read These First

1. **[README.md](README.md)** - 5 minute quick start
2. **[notes.md](notes.md)** - Detailed teaching material
3. **[INDEX.md](INDEX.md)** - Complete index

Then start with Exercise 01!

---

## File Locations

All files are organized like this:

```
04_error_handling_collections/
├── START_HERE.md          ← You are here
├── README.md              ← Quick reference
├── notes.md               ← Teaching material
├── INDEX.md               ← Complete index
├── exercises/             ← Try these first
│   ├── e01_result.rs
│   ├── e02_error_handling.rs
│   ├── e03_vectors.rs
│   ├── e04_hashmaps.rs
│   └── e05_data_pipeline.rs
└── solutions/             ← Check against these
    ├── e01_result.rs
    ├── e02_error_handling.rs
    ├── e03_vectors.rs
    ├── e04_hashmaps.rs
    └── e05_data_pipeline.rs
```

---

## One More Thing

### The Most Important Concept in This Module

The **? operator** is how Rust handles errors elegantly. Instead of this Python code:

```python
def read_and_parse(path):
    try:
        with open(path) as f:
            content = f.read()
        return int(content.strip())
    except (FileNotFoundError, ValueError) as e:
        return None
```

You write this Rust code:

```rust
fn read_and_parse(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    Ok(content.trim().parse()?)
}
```

The ? operator:
- Extracts the value from Ok
- Returns early with Err if needed
- Automatically converts error types with From

**Master this and you'll be 80% of the way to Rust expertise.**

---

## Ready to Start?

**Next step:** Open and read [README.md](README.md) (5 minutes)

Then start with [exercises/e01_result.rs](exercises/e01_result.rs)

Good luck! You've got this!

---

**Module:** 04: Error Handling & Collections
**For:** Python ML Engineers Learning Rust
**Time:** 4-5 hours
**Difficulty:** Beginner to Intermediate
**Status:** Complete with all solutions
