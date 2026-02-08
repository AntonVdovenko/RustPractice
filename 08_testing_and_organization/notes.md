# Module 08: Testing & Project Organization

Welcome! This module teaches you how Rust handles testing and code organization. As a Python ML engineer, you're familiar with `pytest` and `unittest`, but Rust's approach is different and integrated into the language itself.

## Table of Contents
1. [Testing in Rust](#testing-in-rust)
2. [Modules & Code Organization](#modules--code-organization)
3. [Cargo & Project Structure](#cargo--project-structure)
4. [Best Practices](#best-practices)

---

## Testing in Rust

### Overview

Rust has testing built into the language and Cargo. Tests are written as regular functions marked with `#[test]` attribute. This is different from Python where you use separate testing frameworks like `pytest` or `unittest`.

**Key differences from Python:**
- Tests live in the same files as code (or in separate test files)
- No need for separate test runners—`cargo test` is built-in
- Tests are compiled separately (zero overhead in release builds)
- Testing framework is in stdlib—no external dependency needed for basic tests

### Unit Tests Basics

#### The `#[test]` Attribute

```rust
#[test]
fn test_addition() {
    assert_eq!(2 + 2, 4);
}
```

This is the simplest unit test. The `#[test]` attribute tells Rust this function should run as a test.

#### Assertion Macros

| Macro | Purpose | Python Equivalent |
|-------|---------|-------------------|
| `assert!(condition)` | Panic if false | `assert condition` |
| `assert_eq!(left, right)` | Panic if not equal | `assert left == right` |
| `assert_ne!(left, right)` | Panic if equal | `assert left != right` |

```rust
#[test]
fn test_assertions() {
    // Basic assertion
    assert!(5 > 3);

    // Equality assertion with optional message
    assert_eq!(5 + 2, 7, "Addition failed!");

    // Inequality assertion
    assert_ne!(5, 3);
}
```

#### Convention: Test Module with `#[cfg(test)]`

Best practice is to put unit tests in a `#[cfg(test)]` module at the end of the file:

```rust
// calculator.rs

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(5, 3), 2);
    }
}
```

**Why `#[cfg(test)]`?**
- `cfg(test)` means "compile this only during testing"
- Reduces compiled binary size (tests don't ship to production)
- `use super::*;` imports public items from the parent module

**Comparison to Python:**
```python
# Python approach (pytest)
# calculator.py
def add(a, b):
    return a + b

# test_calculator.py (separate file)
import pytest
from calculator import add

def test_add():
    assert add(2, 3) == 5
```

With Rust, the test is in the same file but only compiled during testing.

#### Testing Functions That Return `Result<T, E>`

In Rust, functions often return `Result` instead of throwing exceptions. Tests can use `?` operator:

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divide_success() -> Result<(), String> {
        assert_eq!(divide(10.0, 2.0)?, 5.0);
        Ok(())
    }

    #[test]
    fn test_divide_by_zero() {
        let result = divide(10.0, 0.0);
        assert!(result.is_err());
    }
}
```

**Key insight:** When a test function returns `Result<(), E>`, the test passes if `Ok(())` is returned and fails if `Err` is returned. This is cleaner than panicking.

### Testing for Panics: `#[should_panic]`

When you want to verify that code *should* panic:

```rust
#[test]
#[should_panic]
fn test_panic() {
    panic!("This panic is expected!");
}

#[test]
#[should_panic(expected = "Division by zero")]
fn test_specific_panic_message() {
    panic!("Division by zero is not allowed");
}
```

**When to use:**
- Verify defensive code that panics on invalid input
- Test invariant violations
- Less common than testing `Result` types

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output printed (by default output is captured)
cargo test -- --nocapture

# Run a specific test
cargo test test_add

# Run tests that match a pattern
cargo test divide

# Show test names without running
cargo test -- --list

# Run single-threaded (default is parallel)
cargo test -- --test-threads=1
```

**Key differences from Python:**
- Python: `pytest`, `python -m pytest`
- Rust: `cargo test` built-in

### Integration Tests

Integration tests live in `tests/` directory and test your crate as an external user would:

```
project/
├── src/
│   ├── lib.rs
│   └── main.rs
├── tests/
│   └── integration_test.rs
```

**tests/integration_test.rs:**
```rust
use my_project::calculator::{add, subtract};

#[test]
fn test_full_workflow() {
    let result = add(5, 3);
    assert_eq!(result, 8);

    let result = subtract(result, 2);
    assert_eq!(result, 6);
}
```

**Why separate from unit tests?**
- Tests only the public API
- Simulates external usage
- Can't access private functions
- Encourages good API design

### Documentation Tests (Doc Tests)

Code examples in doc comments are compiled and run as tests:

```rust
/// Adds two numbers.
///
/// # Examples
///
/// ```
/// use my_crate::add;
///
/// assert_eq!(add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

Run doc tests:
```bash
cargo test --doc
```

**Benefits:**
- Documentation stays in sync with code
- Examples are verified to work
- Great for ML engineers: document expected outputs!

Example for an ML function:
```rust
/// Computes F1 score from precision and recall.
///
/// # Examples
///
/// ```
/// use ml_lib::f1_score;
///
/// let f1 = f1_score(0.9, 0.85);
/// assert!((f1 - 0.8737) < 0.0001); // Approximate equality
/// ```
pub fn f1_score(precision: f64, recall: f64) -> f64 {
    2.0 * (precision * recall) / (precision + recall)
}
```

### Test Organization Best Practices

1. **Unit tests in same file, `#[cfg(test)]` module**
   - Tests closely associated with implementation
   - Quick to write and run
   - Can test private functions

2. **Integration tests in `tests/` directory**
   - Test public API only
   - Test interactions between modules
   - Verify complete workflows

3. **Doc tests for usage examples**
   - Keep documentation up-to-date
   - Verify API contracts
   - Help users understand usage

4. **Descriptive test names**
   ```rust
   #[test]
   fn test_divide_by_zero_returns_error() { }

   #[test]
   fn test_add_positive_numbers() { }

   #[test]
   fn test_subtract_with_negative_result() { }
   ```

### Test Helpers and Fixtures

Create helper functions in your test module:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn setup_calculator() -> Calculator {
        Calculator::new()
    }

    #[test]
    fn test_with_fixture() {
        let mut calc = setup_calculator();
        calc.add(5);
        assert_eq!(calc.result(), 5);
    }
}
```

---

## Modules & Code Organization

### The Module System Overview

Rust's module system is different from Python's:

| Aspect | Rust | Python |
|--------|------|--------|
| Declaration | `mod name { }` or `mod name;` | N/A (files are modules) |
| File structure | Can nest via directories | Files can nest anywhere |
| Visibility | Explicit (`pub`) | No built-in visibility |
| Re-exports | `pub use` | Import and assign to `__all__` |

### Declaring Modules

#### Inline Modules
```rust
mod greetings {
    pub fn say_hello() {
        println!("Hello!");
    }
}
```

#### File-based Modules
When you have a file `src/greetings.rs`:
```rust
// src/lib.rs or src/main.rs
mod greetings;  // Includes contents of greetings.rs

fn main() {
    greetings::say_hello();
}
```

**src/greetings.rs:**
```rust
pub fn say_hello() {
    println!("Hello!");
}
```

#### Directory-based Modules (Submodules)
```
src/
├── lib.rs
└── greetings/
    ├── mod.rs
    ├── english.rs
    └── spanish.rs
```

**src/lib.rs:**
```rust
mod greetings;  // Loads greetings/mod.rs
```

**src/greetings/mod.rs:**
```rust
pub mod english;
pub mod spanish;
```

**src/greetings/english.rs:**
```rust
pub fn hello() {
    println!("Hello!");
}
```

**Usage:**
```rust
greetings::english::hello();  // Must use full path
```

### Visibility: Making Items Public

By default, items are private. Three levels of visibility:

```rust
// Private (default) - only accessible in current module and children
fn private_fn() { }

// Public everywhere
pub fn public_fn() { }

// Public in current crate only
pub(crate) fn crate_private_fn() { }

// Public to parent module only
pub(super) fn parent_only_fn() { }

// Public to specific module
pub(in my_module) fn module_only_fn() { }
```

### The `use` Statement

Import items to avoid repeating full paths:

```rust
use my_module::submodule::function;

fn main() {
    function();  // Instead of my_module::submodule::function()
}
```

**Common patterns:**
```rust
// Import single item
use std::collections::HashMap;

// Import multiple items
use std::collections::{HashMap, HashSet};

// Import all public items (use cautiously)
use std::collections::*;

// Rename on import
use std::collections::HashMap as Map;

// Re-export (public use)
pub use crate::internal::Item;  // Users can access via root
```

### Re-exports: `pub use`

Make a private module item available at a higher level:

```rust
// lib.rs
mod internal {
    pub struct Thing;
}

// Users have to know about internal: use my_crate::internal::Thing
// Better: re-export
pub use internal::Thing;
// Now: use my_crate::Thing
```

Comparison to Python:
```python
# Python approach
# internal.py
class Thing:
    pass

# __init__.py
from internal import Thing
__all__ = ['Thing']  # Public API

# Users: from my_package import Thing
```

### Module Example: ML Metrics Library

```rust
// src/lib.rs
pub mod metrics {
    pub mod classification {
        pub fn accuracy(correct: u32, total: u32) -> f64 {
            correct as f64 / total as f64
        }

        pub fn precision(tp: u32, fp: u32) -> f64 {
            tp as f64 / (tp + fp) as f64
        }
    }

    pub mod regression {
        pub fn mse(predictions: &[f64], targets: &[f64]) -> f64 {
            predictions
                .iter()
                .zip(targets)
                .map(|(p, t)| (p - t).powi(2))
                .sum::<f64>()
                / predictions.len() as f64
        }
    }
}

// Re-export commonly used items
pub use metrics::classification::accuracy;
pub use metrics::classification::precision;
```

Usage:
```rust
use my_ml_lib::accuracy;  // Because of pub use
use my_ml_lib::metrics::regression::mse;

let acc = accuracy(95, 100);
let error = mse(&[1.0, 2.0], &[1.1, 2.1]);
```

---

## Cargo & Project Structure

### Cargo.toml Structure

**Basic structure:**
```toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2021"
authors = ["Your Name <you@example.com>"]
description = "A brief description"
license = "MIT"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }

[dev-dependencies]
criterion = "0.5"

[lib]
name = "my_project"
path = "src/lib.rs"

[[bin]]
name = "my_app"
path = "src/main.rs"
```

**Key sections:**
- `[package]`: Metadata about your project
- `[dependencies]`: Runtime dependencies
- `[dev-dependencies]`: Dependencies only for testing/benchmarking
- `[lib]`: Library configuration
- `[[bin]]`: Binary target configuration

### Project Structure

**Standard layout:**
```
my_project/
├── Cargo.toml
├── Cargo.lock              # Lock file (commit to git for binaries)
├── src/
│   ├── lib.rs              # Library root
│   ├── main.rs             # Binary root (if both lib and bin)
│   ├── module1.rs
│   └── module2/
│       ├── mod.rs
│       └── submodule.rs
├── tests/                  # Integration tests
│   └── integration_test.rs
├── examples/               # Example programs (optional)
│   └── example.rs
├── benches/                # Benchmarks (optional)
│   └── benchmark.rs
├── docs/                   # Documentation (optional)
└── README.md
```

### Common Cargo Commands

```bash
# Build project
cargo build                    # Debug build
cargo build --release         # Optimized build

# Run binary
cargo run                      # Debug
cargo run --release           # Optimized
cargo run --bin my_bin        # Specific binary

# Testing
cargo test                     # All tests
cargo test --lib             # Unit tests only
cargo test --test             # Integration tests only
cargo test --doc             # Doc tests only
cargo test -- --nocapture    # Show println! output

# Code quality
cargo clippy                   # Lint warnings
cargo fmt                      # Auto-format code
cargo fmt --check            # Check without modifying

# Documentation
cargo doc                      # Generate docs
cargo doc --open             # Generate and open in browser

# Other useful commands
cargo check                    # Fast syntax/type check (no compile)
cargo clean                    # Remove build artifacts
cargo tree                     # Show dependency tree
cargo outdated                # Check for outdated dependencies
```

### Dependencies and Versions

**Specifying versions:**
```toml
[dependencies]
# Exact version
serde = "1.0.0"

# Caret (compatible): 1.0.0 <= x < 2.0.0
serde = "1.0"
serde = "1.2.3"

# Tilde (patch-compatible): 1.2.3 <= x < 1.3.0
serde = "~1.2.3"

# Asterisk (any): >= 0 (rarely used)
serde = "*"

# Range
serde = ">= 1.0, < 2.0"

# With git
my_lib = { git = "https://github.com/user/repo" }

# With features
serde = { version = "1.0", features = ["derive", "json"] }

# Optional dependency
regex = { version = "1.0", optional = true }

[features]
default = []
regex_support = ["regex"]  # Enable with: cargo build --features regex_support
```

### Dev Dependencies

Tests, benchmarks, and examples use `[dev-dependencies]`:

```toml
[dev-dependencies]
criterion = "0.5"      # Benchmarking
proptest = "1.0"       # Property-based testing
tempfile = "3.0"       # Temporary files for tests
```

These are only compiled when running tests/benches and don't bloat production binaries.

### Workspaces

For multi-crate projects:

```toml
# workspace root Cargo.toml
[workspace]
members = ["crate1", "crate2", "shared"]

[workspace.dependencies]
serde = "1.0"  # Shared version across crates
```

Then each member has its own `Cargo.toml`.

### Popular Crates to Know

As an ML engineer, these are essential:

| Crate | Use Case | Python Equivalent |
|-------|----------|-------------------|
| **serde** | Serialization (JSON, TOML, etc.) | `json`, `pickle` |
| **tokio** | Async runtime | `asyncio` |
| **rayon** | Data parallelism | `multiprocessing` |
| **ndarray** | N-dimensional arrays | `numpy` |
| **polars** | DataFrames | `pandas` |
| **tensorflow-rust** | Deep learning | `tensorflow` |
| **anyhow** | Error handling | Exception handling |
| **thiserror** | Custom error types | Custom exceptions |
| **clap** | CLI arguments | `argparse`, `click` |
| **log** + **tracing** | Logging | `logging` |

### Feature Flags

Conditional compilation:

```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }

[features]
default = ["basic"]
basic = []
advanced = ["serde"]
all = ["basic", "advanced"]
```

```rust
#[cfg(feature = "advanced")]
pub fn advanced_function() {
    // Only compiled if feature enabled
}
```

Enable features:
```bash
cargo build --features advanced
cargo build --all-features
cargo build --no-default-features
```

---

## Best Practices

### Testing Best Practices

1. **Test behavior, not implementation**
   ```rust
   // Good: tests what function does
   #[test]
   fn test_divide_returns_correct_result() {
       assert_eq!(divide(10.0, 2.0), Ok(5.0));
   }

   // Avoid: tests internal details
   #[test]
   fn test_divide_checks_denominator_first() {
       // ...
   }
   ```

2. **Use Result in tests when appropriate**
   ```rust
   #[test]
   fn test_something() -> Result<(), Box<dyn std::error::Error>> {
       let result = some_operation()?;
       assert_eq!(result, expected);
       Ok(())
   }
   ```

3. **Test edge cases**
   ```rust
   #[test]
   fn test_empty_input() { }

   #[test]
   fn test_single_element() { }

   #[test]
   fn test_large_input() { }

   #[test]
   fn test_negative_values() { }
   ```

4. **Use descriptive test names**
   - Include what you're testing
   - Include the expected behavior
   - `test_add_positive_numbers`, not `test_add`

### Code Organization Best Practices

1. **Keep modules focused**
   - One responsibility per module
   - 200-500 lines per file is healthy

2. **Make the public API clear**
   ```rust
   // Bad: expose everything
   pub fn internal_helper() { }
   pub fn implementation_detail() { }
   pub fn actual_public_api() { }

   // Good: only public what's needed
   pub fn actual_public_api() { }
   // Keep helpers private
   ```

3. **Use pub(crate) for internal APIs**
   ```rust
   pub(crate) fn helper() { }  // Used within crate, not public outside
   ```

4. **Re-export commonly used items**
   ```rust
   // lib.rs
   pub use submodule::Item;
   pub use other_module::Function;

   // Users: use my_crate::{Item, Function}
   ```

5. **Group related functionality**
   ```rust
   // Good: organized
   mod metrics {
       pub mod classification { }
       pub mod regression { }
   }

   // Less good: scattered
   mod accuracy { }
   mod precision { }
   mod recall { }
   mod f1_score { }
   ```

### Rust vs Python Organization

**Python approach:**
```python
# my_package/
#   __init__.py
#   module1.py
#   module2.py
#   subpackage/
#     __init__.py
#     submodule.py

from my_package import module1
from my_package.subpackage import submodule
```

**Rust approach:**
```
// src/
//   lib.rs
//   module1.rs
//   module2.rs
//   subpackage/
//     mod.rs
//     submodule.rs

use my_crate::module1;
use my_crate::subpackage::submodule;
```

**Key differences:**
- Python: implicit module structure based on file system
- Rust: explicit via `mod` declarations
- Python: `__init__.py` makes directories packages
- Rust: `mod.rs` makes directories modules
- Python: `__all__` for public API
- Rust: `pub` keyword for visibility

---

## Summary

| Topic | Key Takeaway |
|-------|--------------|
| **Unit Tests** | Use `#[test]` and assertion macros; organize in `#[cfg(test)]` modules |
| **Integration Tests** | Put in `tests/` directory; test public API only |
| **Doc Tests** | Write examples in doc comments; they get tested automatically |
| **Running Tests** | `cargo test` with options like `--nocapture`, `--test-threads=1` |
| **Modules** | Explicit structure; files/directories = modules with `mod` keyword |
| **Visibility** | Default private; use `pub`, `pub(crate)`, `pub(super)` |
| **Use Statements** | Import items to avoid full path names; `pub use` for re-exports |
| **Cargo** | Single source of truth for build; `cargo build/test/doc/fmt/clippy` |
| **Dependencies** | Separate `[dependencies]` from `[dev-dependencies]`; use semantic versioning |

---

## Next Steps

1. Write your first unit tests with assertion macros
2. Organize code into modules with proper visibility
3. Set up integration tests in `tests/` directory
4. Add documentation with doc tests
5. Practice using `cargo test`, `cargo fmt`, `cargo clippy`
6. Explore crates.io for useful libraries (especially for ML/data work)

Happy testing and organizing!
