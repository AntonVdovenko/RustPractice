# Module 08: Quick Reference Guide

## Testing Cheat Sheet

### Basic Unit Test
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_something() {
        assert_eq!(2 + 2, 4);
    }
}
```

### Assertion Macros
```rust
assert!(condition);              // Panic if false
assert_eq!(left, right);         // Panic if not equal
assert_ne!(left, right);         // Panic if equal
assert_eq!(left, right, "msg");  // With custom message
```

### Testing Results
```rust
#[test]
fn test_result_success() -> Result<(), String> {
    let result = some_function()?;  // Use ? operator
    assert_eq!(result, expected);
    Ok(())
}

#[test]
fn test_result_error() {
    assert!(some_function().is_err());
}
```

### Testing Panics
```rust
#[test]
#[should_panic]
fn test_panics() {
    panic!("Expected panic");
}

#[test]
#[should_panic(expected = "specific message")]
fn test_specific_panic() {
    panic!("specific message");
}
```

### Test Organization
```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_basic() {
        assert_eq!(add(2, 2), 4);
    }
}
```

### Running Tests
```bash
cargo test                        # All tests
cargo test test_add              # Specific test
cargo test -- --nocapture       # Show println!
cargo test -- --test-threads=1  # Single-threaded
cargo test --lib                # Unit tests only
cargo test --test               # Integration tests only
cargo test --doc                # Doc tests only
```

---

## Module System Cheat Sheet

### Declare a Module
```rust
// File-based
mod utils;  // Loads utils.rs

// Inline
mod utils {
    fn helper() {}
}

// Directory-based
mod utils;  // Loads utils/mod.rs
```

### Visibility Levels
```rust
pub fn public_fn() {}           // Public everywhere
fn private_fn() {}              // Private (default)
pub(crate) fn crate_fn() {}     // Public in crate only
pub(super) fn parent_fn() {}    // Public to parent module
pub(in path::to) fn path_fn() {}  // Public to specific module
```

### Use Statements
```rust
use std::collections::HashMap;           // Single item
use std::collections::{HashMap, Vec};    // Multiple items
use std::collections::*;                 // All items (rarely used)
use std::collections::HashMap as Map;    // Rename
use crate::module::Item;                 // Absolute path
use super::module::Item;                 // Relative to parent
```

### Re-exports
```rust
pub use crate::internal::Item;  // Users can: use crate::Item
```

### Module Hierarchy
```
crate root
├── module_a
│   ├── pub fn public()
│   └── fn private()
├── module_b
│   └── pub mod sub
│       └── pub fn something()
└── pub use module_a::public  // Re-export
```

### Nested Modules Pattern
```rust
pub mod metrics {
    pub mod classification {
        pub fn accuracy(tp: u32, tn: u32, fp: u32, fn_: u32) -> f64 { }
    }
    pub mod regression {
        pub fn mse(pred: &[f64], target: &[f64]) -> f64 { }
    }
}

// Usage
use metrics::classification::accuracy;
use metrics::regression::mse;
```

---

## Doc Tests Cheat Sheet

### Basic Doc Test
```rust
/// Adds two numbers.
///
/// # Examples
///
/// ```
/// assert_eq!(add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### Doc Test with Imports
```rust
/// Gets the first element.
///
/// # Examples
///
/// ```
/// use my_crate::first;
/// assert_eq!(first(&[1, 2, 3]), Some(&1));
/// ```
pub fn first(v: &[i32]) -> Option<&i32> {
    v.first()
}
```

### Doc Test Attributes
```rust
/// # Examples
///
/// ```ignore
/// // This won't be tested
/// ```

/// ```no_run
/// // Compiles but doesn't run
/// std::process::Command::new("sh")
///     .arg("-c")
///     .arg("echo hello")
///     .output()
///     .unwrap();
/// ```

/// ```should_panic
/// panic!("This should panic")
/// ```
```

### Run Doc Tests
```bash
cargo test --doc           # All doc tests
rustc --test file.rs       # Compile and run
```

---

## Cargo.toml Cheat Sheet

### Basic Structure
```toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = "1.0"
tokio = { version = "1.0", features = ["full"] }

[dev-dependencies]
criterion = "0.5"  # Only for tests/benches
```

### Dependency Versions
```toml
serde = "1.0"              # Compatible releases: >=1.0.0, <2.0.0
serde = "1.2.3"            # Exact version
serde = "~1.2"             # Patch level: >=1.2.0, <1.3.0
serde = ">= 1.0, < 2.0"    # Range
```

### Features
```toml
[dependencies]
my_lib = { version = "1.0", features = ["feature1", "feature2"] }

[features]
default = []
full = ["feature1", "feature2"]
```

---

## Python ML Engineer Bridge

### Testing Comparison
```python
# Python (pytest)
def test_add():
    assert add(2, 2) == 4

def test_divide_by_zero():
    with pytest.raises(ZeroDivisionError):
        divide(10, 0)
```

```rust
// Rust
#[test]
fn test_add() {
    assert_eq!(add(2, 2), 4);
}

#[test]
fn test_divide_by_zero() {
    assert!(divide(10.0, 0.0).is_err());
}
```

### Module Comparison
```python
# Python: implicit
# my_package/
#   __init__.py
#   metrics.py
#   preprocessing.py
from my_package.metrics import accuracy
```

```rust
// Rust: explicit
// src/lib.rs
pub mod metrics;
pub mod preprocessing;

use metrics::accuracy;
```

### Organization Comparison
```python
# Python: test files separate
# my_project/
#   src/
#     utils.py
#   tests/
#     test_utils.py
```

```rust
// Rust: tests in same file
// src/utils.rs
pub fn helper() { }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_helper() { }
}
```

---

## Common Patterns

### Test Fixtures/Helpers
```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Data {
        Data { /* ... */ }
    }

    #[test]
    fn test_with_fixture() {
        let data = setup();
        // Use data
    }
}
```

### Parameterized Tests (Macro)
```rust
macro_rules! test_cases {
    ($($input:expr, $expected:expr),+) => {
        $(
            assert_eq!(function($input), $expected);
        )+
    }
}

#[test]
fn test_multiple() {
    test_cases!(
        1, 2,
        3, 4,
        5, 6
    );
}
```

### Integration Test Structure
```
src/lib.rs          # Public API
tests/integration.rs # Test public API

// In integration test
use my_crate::public_item;

#[test]
fn test_workflow() {
    // Test complete flows
}
```

---

## File Organization Best Practices

### Single File Project
```rust
// main.rs or lib.rs
pub mod models {
    pub struct Model {}
}

pub mod metrics {
    pub fn accuracy() {}
}

#[cfg(test)]
mod tests {
    use super::*;
    // Tests here
}
```

### Multi-File Project
```
src/
├── lib.rs
├── models/
│   ├── mod.rs
│   ├── linear_regression.rs
│   └── decision_tree.rs
├── metrics/
│   ├── mod.rs
│   ├── classification.rs
│   └── regression.rs
└── preprocessing/
    ├── mod.rs
    └── scaling.rs

tests/
└── integration_test.rs
```

### Module Re-exports
```rust
// src/lib.rs
pub mod models;
pub mod metrics;

// Public API
pub use models::LinearRegression;
pub use metrics::{accuracy, precision, recall};
```

---

## Common Mistakes to Avoid

### Mistake 1: Forgetting to make items public
```rust
// Wrong: can't access in tests
mod utils {
    fn helper() {}
}

// Right:
pub mod utils {
    pub fn helper() {}
}
```

### Mistake 2: Using wrong assertion
```rust
// Wrong: no good error message
assert!(add(2, 2) == 4);

// Right: shows what's different
assert_eq!(add(2, 2), 4);
```

### Mistake 3: Panicking in tests instead of returning Result
```rust
// Wrong: poor error reporting
#[test]
fn test_result() {
    let result = operation().unwrap();
}

// Right: better error handling
#[test]
fn test_result() -> Result<(), Box<dyn std::error::Error>> {
    let result = operation()?;
    Ok(())
}
```

### Mistake 4: Mixing pub and public API confusion
```rust
// Wrong: exposes internals
pub struct Data {
    pub internal_field: Vec<i32>,
}

// Right: encapsulation
pub struct Data {
    internal_field: Vec<i32>,
}

impl Data {
    pub fn new() -> Self { }
    pub fn get_field(&self) -> &[i32] { }
}
```

### Mistake 5: Not organizing tests with #[cfg(test)]
```rust
// Wrong: test code in production
pub fn helper() {}

#[test]
fn test_helper() {}

// Right: conditional compilation
pub fn helper() {}

#[cfg(test)]
mod tests {
    #[test]
    fn test_helper() {}
}
```

---

## Exercise Quick Reference

| Exercise | Focus | Key Skills |
|----------|-------|-----------|
| e01 | Unit tests | Assertions, test organization |
| e02 | Test patterns | Panics, Results, helpers, macros |
| e03 | Modules | Visibility, nesting, re-exports |
| e04 | Documentation | Doc comments, examples, tests |
| e05 | Full project | Everything combined, ML context |

---

## Debugging Tips

### Test Won't Compile
- Check visibility: make items `pub` if tests need them
- Check module imports: use `use super::*;` in test modules
- Check syntax: assertions need two arguments

### Test Panics Unexpectedly
- Use `#[should_panic]` if that's expected
- Check Result errors: use `.is_err()` or `.is_ok()`
- Print values: use `println!` with `-- --nocapture`

### Tests Pass But Code Doesn't Compile
- Check `#[cfg(test)]` scoping
- Private items in test modules stay private
- Test-only dependencies don't affect compilation

---

## Resources for Further Learning

### Rust Official
- https://doc.rust-lang.org/book/ch11-00-testing.html
- https://doc.rust-lang.org/cargo/

### Python ML Context
- Keep using numpy/pandas knowledge for algorithms
- Translate Python data structures to Rust types
- ML metrics formulas are the same, just different syntax

### Tools
- `cargo clippy`: Lint suggestions
- `cargo fmt`: Auto-format code
- `cargo test -- --nocapture`: See output
- `cargo doc --open`: Browse documentation
