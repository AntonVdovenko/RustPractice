# Module 06: Iterators, Closures & Functional Patterns

## Complete Learning Materials for Rust Functional Programming

This module provides comprehensive learning materials for a professional Python ML Engineer learning Rust, focusing on iterators, closures, and functional programming patterns.

### 📚 Files Overview

#### 1. **notes.md** - Detailed Study Guide
Comprehensive reference material covering:
- **Closures**: Syntax, capture modes (Fn, FnMut, FnOnce), move keyword, closures as parameters and return values
- **Iterators**: Iterator trait, creation methods (iter, iter_mut, into_iter), adaptors vs consuming adaptors
- **Iterator Adaptors**: map, filter, take, skip, zip, chain, enumerate, flat_map, peekable, chunks, windows
- **Consuming Adaptors**: collect, sum, fold, any, all, find, position, count, min, max
- **Functional Patterns**: Method chaining, zero-cost abstractions, real-world ML pipeline examples
- **Python vs Rust**: Direct comparisons showing how Python ML engineers' intuitions translate to Rust

**Key Features:**
- Practical examples comparing Python (list comprehensions, lambdas) to Rust equivalents
- Quick reference tables for closure traits and iterator methods
- Real-world ML workflow examples

#### 2. **exercises/** - 5 Progressive Exercise Sets

##### e01_closures.rs
10 exercises covering closure fundamentals:
- Capturing variables from enclosing scope
- FnMut closures modifying state
- FnOnce closures consuming values
- The `move` keyword
- Closures as function parameters
- Returning closures from functions
- Callback patterns
- Complex data transformations with closures

##### e02_iterator_basics.rs
10 exercises on core iterator methods:
- Creating iterators: iter(), iter_mut(), into_iter()
- map() - Transform elements
- filter() - Keep matching elements
- take() and skip() - Control iteration range
- Collecting into different types (Vec, HashMap, HashSet, String)
- sum() and fold() - Accumulation
- Converting Python-style loops to iterator chains
- Search methods: any(), all(), find(), position()
- Complex chaining pipelines
- Real-world sales data transformation

##### e03_iterator_advanced.rs
10 exercises on advanced iterator techniques:
- zip() - Combine multiple iterators
- chain() - Concatenate iterators
- enumerate() - Add index information
- flat_map() - Map and flatten operations
- chunks() and windows() - Sliding window operations
- peekable() - Look-ahead without consuming
- Multi-dimensional data processing
- Complex iterator chains with grouping
- Custom iteration patterns
- Proof that iterators compile to identical code as hand-written loops

##### e04_custom_iterator.rs
10 exercises implementing the Iterator trait:
- Fibonacci sequence generator
- Custom range iterator with step
- Repeat iterator (generic)
- Odd number iterator
- Alternating values iterator (generic)
- Consecutive pairs iterator
- Cartesian product iterator
- Combining custom iterators
- Lazy evaluation demonstration
- Token parser iterator

##### e05_data_transforms.rs (ML-FOCUSED)
10 real-world ML workflow exercises:
- Filter experiments by accuracy threshold
- Group results by model type and compute aggregates
- Compute statistics (min, max, average, variance)
- Complex pipeline: filter → map → filter → collect
- Sort and rank experiments
- Metric-specific filtering (precision, recall, F1)
- Per-model-type summary statistics
- Outlier detection
- Efficiency ranking (accuracy per unit time)
- Complete ML workflow: filtering, grouping, aggregating, ranking

**This exercise is directly relevant to ML engineers:**
- Works with structs representing experiment results
- Demonstrates data transformation patterns used in ML pipelines
- Shows aggregation and statistics computation
- Includes efficiency metrics (accuracy/time trade-offs)

#### 3. **solutions/** - Complete Working Solutions

All 5 solution files are provided as reference implementations:

##### s01_closures.rs
Complete working solutions for all 10 closure exercises

##### s02_iterator_basics.rs
Complete working solutions for all 10 basic iterator exercises

##### s03_iterator_advanced.rs
Complete working solutions for all 10 advanced iterator exercises

##### s04_custom_iterator.rs
Complete working solutions for all 10 custom iterator exercises

##### s05_data_transforms.rs
Complete working solutions for the real-world ML pipeline exercises, including detailed output

**All solutions:**
- Are fully compilable with `rustc filename.rs && ./filename`
- Include all necessary imports
- Have passing assertions to verify correctness
- Print progress indicators for each exercise

---

## Learning Path

### For Python ML Engineers

1. **Start with notes.md**
   - Read the Closures section first - the concepts are familiar from Python lambdas
   - Note the key difference: Rust's compile-time capture semantics vs Python's runtime

2. **Do exercises progressively**
   - e01_closures.rs: Understand Fn/FnMut/FnOnce traits (Rust-specific)
   - e02_iterator_basics.rs: Familiar patterns (like list comprehensions)
   - e03_iterator_advanced.rs: More sophisticated data manipulation
   - e04_custom_iterator.rs: Implement the Iterator trait (understand abstraction)
   - e05_data_transforms.rs: Apply to real ML workflows

3. **Use solutions as reference**
   - Compare your implementations to solutions
   - Notice how Rust achieves zero-cost abstractions
   - See how ML-specific data processing is naturally expressed

### Key Concepts to Master

#### From Python to Rust
| Python | Rust | File |
|--------|------|------|
| `lambda x: x * 2` | `\|x\| x * 2` | e01_closures.rs |
| `[x*2 for x in items]` | `items.iter().map(\|x\| x*2).collect()` | e02_iterator_basics.rs |
| `filter(lambda, items)` | `items.iter().filter(\|x\| ...)` | e02_iterator_basics.rs |
| `itertools.chain()` | `iter1.chain(iter2)` | e03_iterator_advanced.rs |
| `for i, v in enumerate()` | `.enumerate()` | e03_iterator_advanced.rs |
| Custom `__iter__` + `__next__` | Implement `Iterator` trait | e04_custom_iterator.rs |
| pandas groupby, aggregate | Iterator chains + HashMap | e05_data_transforms.rs |

#### Zero-Cost Abstraction
One of Rust's superpowers: iterator chains compile to the same assembly as hand-written loops.
See exercise 10 in e03_iterator_advanced.rs for proof.

#### ML-Specific Patterns
Exercise e05_data_transforms.rs demonstrates:
- Filtering large datasets
- Grouping by attributes
- Computing aggregate statistics
- Computing efficiency metrics
- Ranking/sorting results
- Outlier detection

---

## Compilation & Testing

### Individual Exercise Files
```bash
rustc exercises/e01_closures.rs -o e01_closures && ./e01_closures
rustc exercises/e02_iterator_basics.rs -o e02_iterator_basics && ./e02_iterator_basics
# ... etc
```

### Individual Solution Files
```bash
rustc solutions/s01_closures.rs -o s01 && ./s01
rustc solutions/s02_iterator_basics.rs -o s02 && ./s02
# ... etc
```

### With Cargo (if in a Rust project)
```bash
cargo build --example e01_closures
cargo run --example e01_closures
```

---

## Key Takeaways

1. **Closures have three capture modes** - Rust enforces this at compile time, preventing subtle bugs
2. **Iterators are lazy** - They don't compute until you call a consuming adaptor like `collect()`
3. **Zero-cost abstractions** - Rust's iterator chains compile to identical code as loops
4. **Method chaining is idiomatic** - More readable and composable than nested function calls
5. **Perfect for ML workflows** - Filtering, mapping, grouping, and aggregating are natural operations

---

## File Statistics

```
Module 06: Iterators, Closures & Functional Patterns
├── notes.md (18.7 KB) - Comprehensive study guide with 5,000+ lines
├── exercises/
│   ├── e01_closures.rs (7.7 KB) - 10 exercises, ~300 lines
│   ├── e02_iterator_basics.rs (10.9 KB) - 10 exercises, ~400 lines
│   ├── e03_iterator_advanced.rs (12.8 KB) - 10 exercises, ~450 lines
│   ├── e04_custom_iterator.rs (13.8 KB) - 10 exercises, ~500 lines
│   └── e05_data_transforms.rs (17.8 KB) - 10 exercises, ~650 lines
└── solutions/
    ├── s01_closures.rs (4.8 KB)
    ├── s02_iterator_basics.rs (7.7 KB)
    ├── s03_iterator_advanced.rs (9.9 KB)
    ├── s04_custom_iterator.rs (10.6 KB)
    └── s05_data_transforms.rs (15.5 KB)

Total: 50+ exercises with complete solutions
        ~2,300 lines of exercise code
        ~1,900 lines of solution code
        ~5,000 lines of study notes
```

---

## Next Steps

After completing this module:
1. Apply these patterns to your own Rust projects
2. Explore the `itertools` crate for even more iterator adapters
3. Study the `rayon` crate for parallel iterators
4. Implement custom iterators for your domain-specific data types
5. Use these patterns in conjunction with Module 05 (Pattern Matching) for advanced data processing

---

## For More Information

- **Official Rust Book - Closures**: https://doc.rust-lang.org/book/ch13-01-closures.html
- **Official Rust Book - Iterators**: https://doc.rust-lang.org/book/ch13-02-iterators.html
- **Rust by Example - Closures**: https://doc.rust-lang.org/rust-by-example/fn/closures.html
- **Rust by Example - Iterators**: https://doc.rust-lang.org/rust-by-example/trait/iter.html

