# Module 04: Error Handling & Collections

## Overview

This module teaches professional-grade error handling in Rust and mastery of the core collection types (Vec, String, HashMap). The material is designed for Python ML engineers transitioning to Rust, with practical examples relevant to data processing pipelines.

## File Structure

```
04_error_handling_collections/
├── notes.md                          # Comprehensive teaching notes
├── README.md                         # This file
├── exercises/
│   ├── e01_result.rs               # Working with Result<T, E>
│   ├── e02_error_handling.rs       # Custom error types
│   ├── e03_vectors.rs              # Vec operations (filtering, mapping, sorting)
│   ├── e04_hashmaps.rs             # HashMap operations & word frequency
│   └── e05_data_pipeline.rs        # Complete data pipeline (ML-relevant)
└── solutions/
    ├── e01_result.rs               # Solutions
    ├── e02_error_handling.rs
    ├── e03_vectors.rs
    ├── e04_hashmaps.rs
    └── e05_data_pipeline.rs
```

## How to Use This Material

### 1. Read the Notes First
Start with `notes.md` to understand:
- Why Rust has no exceptions
- The Result<T, E> enum and error propagation
- The ? operator (critical for Rust idioms)
- Custom error types
- Collection types and their use cases

### 2. Work Through Exercises in Order

**Exercise 01: Result<T, E>** (15-20 mins)
- Parse scores with validation
- Implement divide safely
- Chain operations with `and_then`
- Use the `?` operator
- Transform errors with `map_err`

```bash
rustc exercises/e01_result.rs && ./e01_result
```

**Exercise 02: Custom Error Types** (20-25 mins)
- Define a struct error type
- Implement Display and Error traits
- Implement From for automatic conversion
- Use ? with custom errors
- Combine multiple error types

```bash
rustc exercises/e02_error_handling.rs && ./e02_error_handling
```

**Exercise 03: Vec<T> Operations** (25-30 mins)
- Filtering and mapping
- Collecting results
- Sorting and deduplication
- Finding min/max
- Working with iterators
- String/word operations

```bash
rustc exercises/e03_vectors.rs && ./e03_vectors
```

**Exercise 04: HashMap<K, V>** (30-35 mins)
- Word frequency counting
- Grouping data
- The entry API (efficient for updates)
- Merging maps
- Inverting maps
- Building histograms

```bash
rustc exercises/e04_hashmaps.rs && ./e04_hashmaps
```

**Exercise 05: Data Pipeline** (45-60 mins)
- Complete data processing pipeline
- Parsing CSV-like data with proper error handling
- Computing statistics
- Filtering and aggregating
- Generating reports
- **Most relevant to ML engineers** - simulates real data preprocessing

```bash
rustc exercises/e05_data_pipeline.rs && ./e05_data_pipeline
```

### 3. Check Solutions

When stuck or after completing, compare with solutions in `solutions/`:

```bash
rustc solutions/e01_result.rs && ./e01_result
```

## Key Concepts Reference

### Error Handling Decision Tree

```
Does operation have a recoverable failure mode?
  ├─ YES → Return Result<T, E>
  │        ├─ Use ? to propagate
  │        ├─ Use match for complex handling
  │        └─ Use unwrap_or() for simple defaults
  │
  └─ NO → panic! or let it panic
          (array out of bounds, logic errors)
```

### Collection Type Decision Tree

```
What's your use case?
  ├─ Ordered sequence?
  │  ├─ Need fast push/pop at both ends? → VecDeque
  │  └─ Front insertion preferred → Vec
  │
  ├─ Key-value lookup?
  │  ├─ Need sorted order? → BTreeMap
  │  └─ Need fastest lookup? → HashMap
  │
  ├─ Unique values only? → HashSet
  │
  └─ String/text processing?
     └─ Use String for owned, &str for borrowed
```

## Common Patterns from Solutions

### Error Propagation with ?
```rust
fn read_and_parse(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;  // ? propagates if Err
    let num = content.trim().parse()?;
    Ok(num)
}
```

### Filtering and Mapping
```rust
let passing: Vec<i32> = scores
    .iter()
    .filter(|&&s| s >= 70)
    .map(|s| s * 2)
    .collect();
```

### Using Entry API
```rust
for word in sentence.split_whitespace() {
    *frequencies.entry(word).or_insert(0) += 1;
}
```

### Custom Error with From
```rust
impl From<ParseIntError> for MyError {
    fn from(err: ParseIntError) -> Self {
        MyError { reason: err.to_string() }
    }
}

// Now .parse()? automatically converts errors
```

## Testing Your Solutions

Each exercise has a `main()` function with test cases. When you complete each exercise, you should see output like:

```
=== Exercise 01: Result<T, E> ===

Testing parse_score:
  '42': Ok(42)
  '150': Err("Score 150 is outside range 0-100")
  'invalid': Err("'invalid' is not a valid integer")
...
```

All solutions compile and run without panics.

## Tips for Python Developers

| Python | Rust | What's Different |
|--------|------|---|
| try/except | Result + ? | Compiler enforces error handling |
| raise | Err(e) or panic! | No exception stack unwinding |
| list | Vec<T> | Must be homogeneous, generic |
| dict | HashMap<K, V> | Keys and values must be consistent types |
| set | HashSet<T> | Similar semantics, different performance |
| list comprehension | .iter().filter().map().collect() | Iterator adapters instead |

The biggest adjustment: **Error handling is explicit and checked by the compiler.**

## Learning Objectives Checklist

By the end of this module, you should be able to:

- [ ] Explain why Rust has no exceptions
- [ ] Use Result<T, E> for recoverable errors
- [ ] Use panic! for unrecoverable errors
- [ ] Implement the ? operator for error propagation
- [ ] Create custom error types with Display and Error traits
- [ ] Use match, unwrap_or, and other Result combinators
- [ ] Filter, map, and collect with Vec iterators
- [ ] Sort, deduplicate, and find elements in Vec
- [ ] Count frequencies and group data with HashMap
- [ ] Use the entry API for efficient updates
- [ ] Chain multiple operations with iterators
- [ ] Build a complete error-handling data pipeline

## Troubleshooting

### "error[E0382]: use of moved value"
- You're trying to use a value after it's been moved
- Use `&vec` to borrow instead of moving
- Use `.clone()` if you need a copy

### "error[E0308]: mismatched types"
- Type annotations don't match
- Make sure map/filter preserve types correctly
- Use `.copied()` after filtering references

### "error: mismatched types: expected `Result`, found `...`"
- Your function should return Result but is returning a plain value
- Wrap success in Ok()

## Next Steps

After completing this module:

1. **Practice:** Try to build a small CSV data processor that reads, parses, filters, and generates statistics
2. **Explore:** Look at how error handling is done in real Rust libraries (e.g., serde, reqwest)
3. **Advance:** Move to Module 05 covering ownership, borrowing, and lifetimes in depth

## Resources

- Official Rust Book Chapter 9 (Error Handling): https://doc.rust-lang.org/book/ch09-00-error-handling.html
- Rust Collections (Chapter 8): https://doc.rust-lang.org/book/ch08-00-common-collections.html
- Iterator Adapters: https://doc.rust-lang.org/std/iter/trait.Iterator.html

---

**Last Updated:** 2025
**For:** Python ML Engineers Learning Rust
