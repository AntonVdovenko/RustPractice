# Rust Study Plan — From Python to Rust (Beginner → Intermediate)

**Duration:** ~6 weeks (flexible, self-paced)
**Background:** Professional ML Engineer, fluent in Python, zero Rust knowledge
**Goal:** General Rust fluency — ownership, traits, concurrency, ecosystem fundamentals

---

## How This Folder Is Organized

```
Practice/
├── STUDY_PLAN.md              ← You are here
├── cheatsheets/
│   └── python_to_rust.md      ← Quick-reference: Python idiom → Rust equivalent
├── 01_getting_started/        ← Week 1
├── 02_ownership_and_borrowing/← Week 1-2
├── 03_structs_enums_patterns/ ← Week 2
├── 04_error_handling_collections/ ← Week 3
├── 05_traits_generics_lifetimes/  ← Week 3-4
├── 06_iterators_closures_functional/ ← Week 4-5
├── 07_concurrency_smart_pointers/    ← Week 5-6
├── 08_testing_and_organization/      ← Week 6
└── projects/                  ← Mini-projects (start after Module 04)
    ├── p1_guessing_game/
    ├── p2_cli_grep_tool/
    ├── p3_todo_app/
    └── p4_markdown_parser/
```

Each module folder contains:
- `notes.md` — Concept explanations with Python comparisons
- `exercises/` — Standalone `.rs` files to fix or complete (Rustlings-style)
- `solutions/` — Reference solutions

---

## Week-by-Week Plan

### Week 1: Foundations

| Day | Topic | Materials | External Reading |
|-----|-------|-----------|-----------------|
| 1 | Install Rust, cargo basics, Hello World | `01_getting_started/` | [Rust Book Ch.1](https://doc.rust-lang.org/book/ch01-00-getting-started.html) |
| 2 | Variables, mutability, types, functions | `01_getting_started/` | [Rust Book Ch.3](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html) |
| 3 | Control flow (if, loop, while, for) | `01_getting_started/` | [Rust by Example: Flow of Control](https://doc.rust-lang.org/rust-by-example/flow_control.html) |
| 4-5 | Ownership, borrowing, references | `02_ownership_and_borrowing/` | [Rust Book Ch.4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) |

### Week 2: Data Modeling

| Day | Topic | Materials | External Reading |
|-----|-------|-----------|-----------------|
| 1-2 | Ownership deep-dive, slices | `02_ownership_and_borrowing/` | [Rust Book Ch.4.3](https://doc.rust-lang.org/book/ch04-03-slices.html) |
| 3 | Structs, methods, associated functions | `03_structs_enums_patterns/` | [Rust Book Ch.5](https://doc.rust-lang.org/book/ch05-00-structs.html) |
| 4 | Enums and Option<T> | `03_structs_enums_patterns/` | [Rust Book Ch.6](https://doc.rust-lang.org/book/ch06-00-enums.html) |
| 5 | Pattern matching (match, if let) | `03_structs_enums_patterns/` | [Rust by Example: match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html) |

### Week 3: Robustness & Data

| Day | Topic | Materials | External Reading |
|-----|-------|-----------|-----------------|
| 1-2 | Error handling (Result, ?, unwrap, expect) | `04_error_handling_collections/` | [Rust Book Ch.9](https://doc.rust-lang.org/book/ch09-00-error-handling.html) |
| 3 | Vec, String, HashMap | `04_error_handling_collections/` | [Rust Book Ch.8](https://doc.rust-lang.org/book/ch08-00-common-collections.html) |
| 4 | Traits: defining and implementing | `05_traits_generics_lifetimes/` | [Rust Book Ch.10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) |
| 5 | Generics | `05_traits_generics_lifetimes/` | [Rust Book Ch.10.1](https://doc.rust-lang.org/book/ch10-01-syntax.html) |
| **Project** | Start **P1: Guessing Game** | `projects/p1_guessing_game/` | |

### Week 4: Type System Mastery

| Day | Topic | Materials | External Reading |
|-----|-------|-----------|-----------------|
| 1-2 | Lifetimes | `05_traits_generics_lifetimes/` | [Rust Book Ch.10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) |
| 3 | Closures | `06_iterators_closures_functional/` | [Rust Book Ch.13.1](https://doc.rust-lang.org/book/ch13-01-closures.html) |
| 4-5 | Iterators and iterator adaptors | `06_iterators_closures_functional/` | [Rust Book Ch.13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html) |
| **Project** | Start **P2: CLI Grep Tool** | `projects/p2_cli_grep_tool/` | |

### Week 5: Concurrency & Memory

| Day | Topic | Materials | External Reading |
|-----|-------|-----------|-----------------|
| 1-2 | Threads, message passing (channels) | `07_concurrency_smart_pointers/` | [Rust Book Ch.16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) |
| 3 | Shared state (Mutex, Arc) | `07_concurrency_smart_pointers/` | [Rust Book Ch.16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html) |
| 4-5 | Smart pointers (Box, Rc, RefCell) | `07_concurrency_smart_pointers/` | [Rust Book Ch.15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) |
| **Project** | Start **P3: Todo CLI App** | `projects/p3_todo_app/` | |

### Week 6: Professional Rust

| Day | Topic | Materials | External Reading |
|-----|-------|-----------|-----------------|
| 1-2 | Unit tests, integration tests, doc tests | `08_testing_and_organization/` | [Rust Book Ch.11](https://doc.rust-lang.org/book/ch11-00-testing.html) |
| 3 | Modules, crates, packages | `08_testing_and_organization/` | [Rust Book Ch.7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html) |
| 4-5 | Cargo workspace, dependencies, docs | `08_testing_and_organization/` | [Rust Book Ch.14](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html) |
| **Project** | Start **P4: Markdown Parser** | `projects/p4_markdown_parser/` | |

---

## Free External Resources (Bookmarks)

### Primary References
- [The Rust Book](https://doc.rust-lang.org/book/) — The definitive guide, read alongside modules
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — Quick syntax lookups
- [Rust Standard Library Docs](https://doc.rust-lang.org/std/) — API reference

### Interactive Practice
- [Rustlings](https://rustlings.rust-lang.org/) — Install: `cargo install rustlings && rustlings init`
- [Exercism Rust Track](https://exercism.org/tracks/rust) — 99 exercises with optional mentoring
- [Rust by Practice](https://practice.course.rs/) — 100+ hands-on exercises

### Supplementary
- [Google's Comprehensive Rust](https://google.github.io/comprehensive-rust/) — Alternative full course
- [Rust Playground](https://play.rust-lang.org/) — Run Rust in browser, no install needed
- [Rust Cookbook](https://rust-lang-nursery.github.io/rust-cookbook/) — Common task recipes

### For Later: Python ↔ Rust
- [PyO3 Guide](https://pyo3.rs/) — Write Python extensions in Rust
- [Maturin](https://github.com/PyO3/maturin) — Build & publish Rust-based Python packages

---

## Setup Instructions

```bash
# 1. Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Verify installation
rustc --version
cargo --version

# 3. (Optional) Install Rustlings for extra exercises
cargo install rustlings
rustlings init
cd rustlings && rustlings

# 4. Start with Module 01!
cd 01_getting_started/
```

---

## Tips for Python Developers

1. **Let the compiler guide you** — Rust's error messages are famously helpful. Read them carefully.
2. **Ownership is the big hurdle** — Once it clicks (usually week 2-3), everything else follows.
3. **Don't fight the borrow checker** — If your code won't compile, redesign rather than clone() everything.
4. **Use `cargo clippy`** — It's like a super-powered linter that teaches idiomatic Rust.
5. **The Rust Playground is your friend** — Test quick ideas at play.rust-lang.org.
