# How to Use These Exercises in a Real Cargo Project

This guide shows how to convert the exercises into a proper Rust/Cargo project structure.

## Method 1: Standalone Binary Files (Simplest)

Run exercises as standalone programs:

```bash
# Test the solution files
rustc --test solutions/s01_unit_tests.rs && ./s01_unit_tests
rustc --test solutions/s02_test_patterns.rs && ./s02_test_patterns

# Run with output
rustc --test solutions/s01_unit_tests.rs && ./s01_unit_tests -- --nocapture
```

This is perfect for quick learning and doesn't require Cargo setup.

---

## Method 2: Create a Cargo Project for Each Exercise

### Step 1: Create Cargo Projects
```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/08_testing_and_organization

# Create a project for exercise 1
cargo new --lib e01_unit_tests_project
cd e01_unit_tests_project
```

### Step 2: Update Cargo.toml
```toml
[package]
name = "e01_unit_tests"
version = "0.1.0"
edition = "2021"

[dependencies]

[dev-dependencies]
```

### Step 3: Copy Exercise Content to src/lib.rs
```bash
# Copy the exercise solution
cp ../solutions/s01_unit_tests.rs src/lib.rs
```

### Step 4: Run Tests
```bash
cargo test                    # Run all tests
cargo test -- --nocapture   # Show output
cargo test -- --test-threads=1  # Single-threaded
```

---

## Method 3: Unified Cargo Project (Recommended for Learning)

This structure mimics a real ML library project.

### Directory Structure
```
ml_metrics_project/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── bin/
│   │   └── demo.rs
│   ├── metrics/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   └── regression.rs
│   ├── preprocessing/
│   │   ├── mod.rs
│   │   └── scaling.rs
│   └── models/
│       ├── mod.rs
│       └── linear_regression.rs
├── tests/
│   └── integration_test.rs
└── examples/
    └── classification_demo.rs
```

### Create the Project
```bash
cd /sessions/dreamy-tender-faraday/mnt/Practice/08_testing_and_organization
cargo new --lib ml_metrics_project
cd ml_metrics_project
```

### Cargo.toml
```toml
[package]
name = "ml_metrics"
version = "0.1.0"
edition = "2021"
authors = ["Your Name"]
description = "ML metrics library"

[dependencies]

[dev-dependencies]
```

### src/lib.rs
```rust
pub mod metrics;
pub mod preprocessing;
pub mod models;

// Re-exports for convenience
pub use metrics::classification::{accuracy, precision, recall, f1_score};
pub use metrics::regression::{mse, rmse, mae, r_squared};
pub use preprocessing::scaling::{normalize, standardize};
```

### src/metrics/mod.rs
```rust
pub mod classification;
pub mod regression;
```

### src/metrics/classification.rs
```rust
// Copy content from s04_documentation.rs classify module
pub fn accuracy(tp: u32, tn: u32, fp: u32, fn_: u32) -> f64 {
    (tp + tn) as f64 / (tp + tn + fp + fn_) as f64
}

// ... rest of the functions ...

#[cfg(test)]
mod tests {
    // ... tests ...
}
```

### src/preprocessing/mod.rs
```rust
pub mod scaling;
```

### src/preprocessing/scaling.rs
```rust
pub fn normalize(data: &[f64]) -> Vec<f64> {
    // ... implementation ...
}

pub fn standardize(data: &[f64]) -> Vec<f64> {
    // ... implementation ...
}

#[cfg(test)]
mod tests {
    // ... tests ...
}
```

### src/bin/demo.rs (Optional)
```rust
use ml_metrics::{accuracy, mse};

fn main() {
    println!("ML Metrics Demo");

    let acc = accuracy(85, 10, 3, 2);
    println!("Accuracy: {:.2}%", acc * 100.0);

    let predictions = vec![1.0, 2.0, 3.0];
    let targets = vec![1.1, 2.1, 2.9];
    let error = mse(&predictions, &targets);
    println!("MSE: {:.4}", error);
}
```

### tests/integration_test.rs
```rust
use ml_metrics::{accuracy, mse, normalize};

#[test]
fn test_complete_workflow() {
    // Test accuracy calculation
    let acc = accuracy(85, 10, 3, 2);
    assert!(acc > 0.9);

    // Test preprocessing
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let normalized = normalize(&data);
    assert_eq!(normalized[0], 0.0);
    assert_eq!(normalized[4], 1.0);

    // Test regression metrics
    let pred = vec![1.0, 2.0, 3.0];
    let target = vec![1.1, 2.1, 2.9];
    let error = mse(&pred, &target);
    assert!(error < 0.01);
}
```

### Examples Folder (Optional)
```bash
mkdir examples
cat > examples/classification_demo.rs << 'EOF'
use ml_metrics::classify::{accuracy, precision, recall, f1_score};

fn main() {
    let tp = 85;
    let tn = 10;
    let fp = 3;
    let fn_ = 2;

    let acc = accuracy(tp, tn, fp, fn_);

    if let (Ok(prec), Ok(rec)) = (precision(tp, fp), recall(tp, fn_)) {
        let f1 = f1_score(prec, rec);

        println!("Classification Metrics:");
        println!("  Accuracy:  {:.2}%", acc * 100.0);
        println!("  Precision: {:.2}%", prec * 100.0);
        println!("  Recall:    {:.2}%", rec * 100.0);
        println!("  F1 Score:  {:.2}%", f1 * 100.0);
    }
}
EOF
```

### Running Commands
```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test '*'

# Run doc tests
cargo test --doc

# Run examples
cargo run --example classification_demo

# Generate and open documentation
cargo doc --open

# Check code quality
cargo clippy

# Format code
cargo fmt
```

---

## Method 4: Workspace with Multiple Crates (Advanced)

For larger projects with multiple independent libraries:

### Workspace Structure
```
ml_project_workspace/
├── Cargo.toml (workspace file)
├── metrics_lib/
│   ├── Cargo.toml
│   └── src/
├── preprocessing_lib/
│   ├── Cargo.toml
│   └── src/
└── models_lib/
    ├── Cargo.toml
    └── src/
```

### Root Cargo.toml
```toml
[workspace]
members = ["metrics_lib", "preprocessing_lib", "models_lib"]

[workspace.dependencies]
serde = "1.0"
tokio = "1.0"
```

### Building Workspace
```bash
# Build all crates
cargo build --workspace

# Test all crates
cargo test --workspace

# Build specific crate
cargo build -p metrics_lib

# Test specific crate
cargo test -p metrics_lib
```

---

## Mapping Solutions to Cargo Structures

| Solution File | Cargo Location | Command |
|---------------|----------------|---------|
| s01_unit_tests.rs | src/calculator.rs | `cargo test` |
| s02_test_patterns.rs | src/string_utils.rs | `cargo test` |
| s03_modules.rs | src/lib.rs + src/models/ | `cargo test --lib` |
| s04_documentation.rs | src/metrics/ | `cargo test --doc` |
| s05_project_structure.rs | src/lib.rs (full structure) | `cargo test --all` |

---

## Running Both Standalone and in Cargo

You can do both:

```bash
# Standalone (for quick testing)
rustc --test solutions/s05_project_structure.rs && ./s05_project_structure

# In Cargo (for real project)
cargo new ml_metrics
cd ml_metrics
cp ../solutions/s05_project_structure.rs src/lib.rs
cargo test
```

---

## Key Differences: Standalone vs Cargo

| Aspect | Standalone | Cargo |
|--------|-----------|-------|
| **Setup** | Just a .rs file | Full project structure |
| **Running** | `rustc --test file.rs` | `cargo test` |
| **Dependencies** | Manual linking | Cargo.toml |
| **Organization** | Single file | Multiple modules |
| **Publication** | Manual | `cargo publish` |
| **Best For** | Learning | Production code |

---

## Recommended Learning Path

### Week 1: Learn Standalone
```bash
# Run exercises as standalone files
rustc --test exercises/e01_unit_tests.rs && ./e01_unit_tests
rustc --test exercises/e02_test_patterns.rs && ./e02_test_patterns
# ... etc
```

### Week 2: Learn with Cargo
```bash
# Create a Cargo project
cargo new --lib my_ml_lib
cd my_ml_lib
# Copy solution content to src/lib.rs
cargo test
cargo doc --open
```

### Week 3: Real Project
```bash
# Build your own ML metrics library from scratch
# Use Cargo properly with modules, tests, docs
cargo new --lib real_ml_metrics
# Implement features from solutions
# Add comprehensive tests
# Generate documentation
cargo test --doc
```

---

## Common Cargo Commands for These Exercises

```bash
# Setup
cargo new --lib my_project
cd my_project

# Development
cargo build              # Compile
cargo run                # Run binary
cargo test               # Run tests
cargo test -- --nocapture  # Show output
cargo test module::      # Run specific module tests
cargo test --lib         # Unit tests only
cargo test --doc         # Doc tests only

# Code Quality
cargo fmt                # Auto-format
cargo clippy             # Lint suggestions
cargo check              # Fast syntax check
cargo clippy -- -W clippy::all  # Strict linting

# Documentation
cargo doc                # Generate docs
cargo doc --open         # Generate and open
cargo test --doc -- --nocapture  # Run and show doc test output

# Publishing
cargo build --release    # Optimized build
cargo publish            # Publish to crates.io
cargo publish --dry-run  # Test publish
```

---

## Tips for Converting Exercises to Cargo

1. **Copy carefully**: Preserve the module structure
2. **Use #[cfg(test)]**: Keep tests with implementation
3. **Create integration tests**: Put complete workflows in `tests/`
4. **Document thoroughly**: Use /// comments for public APIs
5. **Run tests frequently**: `cargo test` after each change
6. **Check doc tests**: `cargo test --doc` to verify examples
7. **Use clippy**: `cargo clippy` for code improvements

---

## Example: Converting e05 to Cargo

### Initial Setup
```bash
cargo new --lib ml_metrics_lib
cd ml_metrics_lib
```

### src/lib.rs
```rust
pub mod metrics;
pub mod data;
pub mod utils;

pub use metrics::classification::{accuracy, precision, recall, f1_score};
pub use metrics::regression::{mse, rmse, mae, r_squared};
pub use data::{normalize, standardize};
```

### src/metrics/mod.rs
```rust
pub mod classification;
pub mod regression;
```

### src/metrics/classification.rs
Copy content from solution module

### Run Full Test Suite
```bash
cargo test              # All tests
cargo test --doc       # Doc tests
cargo test --lib       # Unit tests
cargo doc --open       # Browse docs
```

That's it! You've converted a exercise solution into a full Cargo project.

---

## Final Notes

- **For Learning**: Use standalone .rs files (rustc --test)
- **For Practice**: Create small Cargo projects
- **For Production**: Use full Cargo workspace with proper structure
- **Always Test**: Whether standalone or Cargo, test frequently
- **Document Code**: Doc comments become tests, which is powerful
