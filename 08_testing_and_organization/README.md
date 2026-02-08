# Module 08: Testing & Project Organization

## Overview

This module teaches comprehensive testing strategies and code organization patterns in Rust, specifically tailored for a Python ML engineer transitioning to Rust.

**Key Topics:**
- Unit tests with assertion macros
- Integration tests and doc tests
- Module system and visibility
- Cargo project structure
- Best practices for test-driven development

## Files in This Module

### Core Material
- **notes.md** (19.8 KB) — Comprehensive notes on all testing and organization topics

### Exercises (in `exercises/` folder)

All exercises are self-contained files that can be run with `rustc --test filename.rs && ./filename`

| File | Topic | Skills |
|------|-------|--------|
| **e01_unit_tests.rs** (2.3 KB) | Unit tests basics | `#[test]`, `#[cfg(test)]`, assertion macros, Result testing |
| **e02_test_patterns.rs** (5.4 KB) | Advanced test patterns | `#[should_panic]`, Result-returning tests, test helpers, parameterized tests with macros |
| **e03_modules.rs** (8.0 KB) | Module organization | Module visibility, pub/pub(crate), nested modules, re-exports |
| **e04_documentation.rs** (12 KB) | Doc comments & doc tests | `///` comments, Examples sections, testing documentation |
| **e05_project_structure.rs** (16 KB) | Complete project structure | Multi-module organization, classification/regression metrics, data preprocessing |

### Solutions (in `solutions/` folder)

Complete, production-quality solutions for all exercises:

| File | Size | Key Features |
|------|------|--------------|
| **s01_unit_tests.rs** | 3.9 KB | Full calculator module with 15+ comprehensive tests |
| **s02_test_patterns.rs** | 7.1 KB | String utilities with multiple test patterns |
| **s03_modules.rs** | 9.7 KB | ML library with proper module hierarchy |
| **s04_documentation.rs** | 13 KB | Fully documented classification & regression metrics |
| **s05_project_structure.rs** | 16 KB | Complete ML metrics library with integration tests |

## Learning Path

### Beginner: Start Here
1. Read **notes.md** sections on "Unit Tests Basics"
2. Complete **e01_unit_tests.rs** exercise
3. Study **s01_unit_tests.rs** solution

### Intermediate: Master Testing Patterns
4. Read **notes.md** sections on "Testing for Panics" and "Testing Functions That Return Result"
5. Complete **e02_test_patterns.rs** exercise
6. Study **s02_test_patterns.rs** solution

### Advanced: Module Organization
7. Read **notes.md** sections on "Modules & Code Organization"
8. Complete **e03_modules.rs** exercise
9. Study **s03_modules.rs** solution

### Professional: Documentation & Integration
10. Read **notes.md** sections on "Documentation Tests"
11. Complete **e04_documentation.rs** exercise
12. Study **s04_documentation.rs** solution

### Capstone: Complete Project
13. Complete **e05_project_structure.rs** exercise (combines all concepts)
14. Study **s05_project_structure.rs** solution

## Running the Files

### Compile and Run Tests
```bash
# Run a test file
rustc --test exercises/e01_unit_tests.rs && ./e01_unit_tests

# Run a solution with tests
rustc --test solutions/s01_unit_tests.rs && ./s01_unit_tests

# With Cargo (in a project directory)
cargo test --lib
cargo test --test integration_test
cargo test --doc
```

### Running Specific Tests
```bash
# Run all tests with output
rustc --test s01_unit_tests.rs && ./s01_unit_tests -- --nocapture

# Run a single test
rustc --test s01_unit_tests.rs && ./s01_unit_tests test_add_positive

# Show test names
rustc --test s01_unit_tests.rs && ./s01_unit_tests -- --list
```

## Key Concepts Summary

### Testing in Rust vs Python

| Aspect | Rust | Python |
|--------|------|--------|
| **Framework** | Built-in (stdlib) | pytest, unittest |
| **Test Syntax** | `#[test]` attribute | `def test_*()` function |
| **Assertions** | `assert!`, `assert_eq!` | `assert x == y` |
| **Organization** | `#[cfg(test)]` module | Separate test files |
| **Panics** | `#[should_panic]` | `pytest.raises(Exception)` |
| **Result Tests** | Return `Result<(), E>` | N/A (exceptions) |

### Module System Comparison

```rust
// Rust: Explicit module declaration
mod my_module {
    pub fn public_fn() {}
    fn private_fn() {}
}

// Use with full or partial path
use my_module::public_fn;
```

```python
# Python: Implicit based on file structure
# my_module.py
def public_fn():
    pass

def _private_fn():  # Convention, not enforced
    pass

# Usage
from my_module import public_fn
```

## Topics Covered in notes.md

### Testing in Rust
- Unit tests: `#[test]`, `#[cfg(test)]`
- Assertion macros: `assert!`, `assert_eq!`, `assert_ne!`
- Testing functions that return `Result<T, E>`
- Testing for panics: `#[should_panic]`
- Running tests: `cargo test` and filtering
- Integration tests in `tests/` directory
- Documentation tests (doc tests)
- Test organization and best practices

### Modules & Code Organization
- Module declaration: `mod`, file-based, directory-based
- Visibility levels: `pub`, `pub(crate)`, `pub(super)`
- `use` statements and imports
- Re-exports with `pub use`
- Module nesting and hierarchies

### Cargo & Project Structure
- Cargo.toml sections: `[package]`, `[dependencies]`, `[dev-dependencies]`
- Project structure and conventions
- Cargo commands: `build`, `test`, `doc`, `clippy`, `fmt`
- Workspaces for multi-crate projects
- Feature flags
- Essential crates for ML: serde, tokio, rayon, ndarray, polars

## ML Context

Since you're an ML engineer, here's how these concepts apply to your work:

### Testing ML Code
```rust
// Test ML pipeline components
#[test]
fn test_accuracy_calculation() {
    // Given
    let tp = 85;
    let fp = 5;
    let tn = 8;
    let fn_ = 2;

    // When
    let accuracy = accuracy(tp, tn, fp, fn_);

    // Then
    assert!((accuracy - 0.93).abs() < 0.01);
}

// Test data preprocessing
#[test]
fn test_normalization_range() {
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let normalized = min_max_scale(&data);

    assert_eq!(normalized[0], 0.0);
    assert_eq!(normalized[4], 1.0);
}
```

### Organizing ML Projects
```
ml_model/
├── src/
│   ├── lib.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── linear_regression.rs
│   │   └── neural_network.rs
│   ├── preprocessing/
│   │   ├── mod.rs
│   │   ├── scaling.rs
│   │   └── encoding.rs
│   └── metrics/
│       ├── mod.rs
│       ├── classification.rs
│       └── regression.rs
├── tests/
│   └── integration_test.rs
└── Cargo.toml
```

## Important Differences from Python

1. **No Dynamic Typing**: Tests must handle concrete types, no duck typing
2. **Ownership**: Tests must respect borrowing rules
3. **Explicit Errors**: No exceptions; use Result types instead
4. **Zero-Cost Tests**: Test code is compiled away in release builds
5. **Deterministic**: No global state issues (unless using Mutex/thread_local)

## Exercises Overview

### Exercise 1: Unit Tests
Implement a calculator module with add, subtract, multiply, divide functions. Write tests covering:
- Basic functionality
- Edge cases (zero, negative numbers)
- Error conditions (division by zero)

**Skills**: Assertion macros, Result testing, test organization

### Exercise 2: Advanced Patterns
String utilities module with different testing approaches:
- Basic tests with assertions
- Tests with `#[should_panic]`
- Result-returning tests with `?` operator
- Test helper functions
- Parameterized-style tests using macros

**Skills**: Multiple test patterns, helpers, macros

### Exercise 3: Module Organization
Build an ML library with proper module structure:
- Nested modules (models, preprocessing, metrics)
- Visibility levels (pub, pub(crate))
- Re-exports for convenient API
- Fixing visibility errors

**Skills**: Module system, visibility, re-exports

### Exercise 4: Documentation
Write fully documented ML metrics functions:
- Doc comments with `///`
- Examples section that compile as tests
- Panics and Errors documentation
- Parameters and Returns documentation

**Skills**: Doc comments, doc tests, documentation testing

### Exercise 5: Complete Project Structure
Capstone exercise combining all concepts:
- Multi-module organization (classification, regression, preprocessing)
- Comprehensive unit tests throughout
- Integration tests for workflows
- ML metrics implementation: accuracy, precision, recall, F1, MSE, RMSE, MAE, R²

**Skills**: All previous skills + project-level organization

## Next Steps After This Module

1. **Module 09**: Error Handling with custom error types (`thiserror`, `anyhow`)
2. **Module 10**: Concurrency patterns (threading, async)
3. **Module 11**: Performance optimization and benchmarking
4. Build a small ML library project combining all skills

## Resources

### In This Module
- **notes.md**: 19.8 KB of detailed explanations
- **5 exercise files**: 43.7 KB of scaffolded code
- **5 solution files**: 49.7 KB of complete implementations

### Official Documentation
- [The Rust Book - Testing](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Cargo Documentation](https://doc.rust-lang.org/cargo/)
- [Rust By Example - Testing](https://doc.rust-lang.org/rust-by-example/testing.html)

## Total Content

- **Notes**: 1 file (19.8 KB)
- **Exercises**: 5 files (43.7 KB) with TODOs
- **Solutions**: 5 files (49.7 KB) fully implemented
- **Total Size**: ~113 KB of comprehensive learning materials

## Tips for Success

1. **Read the notes first** — They provide context and comparisons to Python
2. **Try exercises before looking at solutions** — Struggle is part of learning
3. **Run tests frequently** — Use `-- --nocapture` to see println! output
4. **Experiment with variations** — Try adding/removing tests, changing parameters
5. **Focus on organization** — Good module structure matters more than perfect code
6. **Document as you code** — Doc tests are tests too!

---

Happy learning! This module will give you the confidence to write well-tested, well-organized Rust code.
