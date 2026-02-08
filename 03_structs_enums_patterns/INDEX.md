# Module 03: Structs, Enums & Pattern Matching — Complete Index

## 📋 Overview

Complete learning materials for Module 03, tailored for Python ML engineers learning Rust.

**Total Time**: ~5 days | **Exercises**: 5 progressive | **Solutions**: Fully implemented

---

## 📚 Documentation Files

### 1. **notes.md** (Core Learning Material)
   - **Length**: ~1000 lines, comprehensive guide
   - **Audience**: In-depth conceptual learning
   - **Contains**:
     - Structs: definition, instantiation, field shorthand, update syntax, tuple/unit variants
     - Methods & impl blocks: &self, &mut self, Self, associated functions
     - Derive macros: Debug, Clone, Copy, PartialEq, etc.
     - Enums: variants with data, comparison to Python
     - Option<T>: exhaustive handling of null/none
     - Pattern matching: match expressions, destructuring, guards
     - if let / while let: shorthand patterns
   - **Key Feature**: Python comparisons throughout

### 2. **QUICK_REFERENCE.md** (Syntax Reference)
   - **Length**: ~400 lines, condensed reference
   - **Audience**: Quick lookup during coding
   - **Contains**:
     - Code snippets for every major concept
     - Common patterns and idioms
     - Python vs Rust comparison table
     - Common mistakes and fixes
   - **Format**: Copy-paste friendly

### 3. **LEARNING_PATH.md** (Structured Study Guide)
   - **Length**: ~500 lines, day-by-day roadmap
   - **Audience**: Self-paced learners
   - **Contains**:
     - Your background → Rust concepts mapping
     - 5-phase learning progression (Phase 1-5)
     - Daily schedule recommendations
     - Self-assessment checkpoints
     - Bonus extensions for each phase
     - Common struggles and solutions
   - **Format**: Question-based guidance

### 4. **README.md** (Navigation & Tips)
   - **Length**: ~250 lines, module overview
   - **Audience**: Getting oriented
   - **Contains**:
     - Module overview and key takeaways
     - Exercise descriptions
     - Compilation instructions
     - Common pitfalls
     - Practice progression map

### 5. **INDEX.md** (This File)
   - You are here
   - Complete file listing and descriptions

---

## 🎯 Exercise Files (exercises/ directory)

### e01_structs.rs
**Topic**: Structs, impl blocks, methods, derive macros
**Difficulty**: ⭐ (Beginner)
**Time**: 30-45 minutes
**Learning Objectives**:
- Define struct with named fields
- Implement methods with &self, &mut self
- Create associated functions (::new(), ::square())
- Use derive macros: Debug, Clone, PartialEq

**Tasks**:
1. Rectangle struct with width, height
2. Methods: area(), perimeter(), is_square()
3. Associated functions: new(), square()
4. User struct with name, age, email
5. Methods: is_adult(), description()
6. Associated function: from_parts()

**Key Output**:
```
Rectangle: 10 x 5
Area: 50
Perimeter: 30
Is square? false
```

---

### e02_enums.rs
**Topic**: Enums, variants with data, methods on enums
**Difficulty**: ⭐⭐ (Intermediate)
**Time**: 45-60 minutes
**Learning Objectives**:
- Define enum with tuple, struct, unit variants
- Implement methods on enums using match
- Work with Heron's formula (geometry)
- Compose enums: ColoredShape

**Tasks**:
1. Shape enum: Circle(f64), Rectangle{width, height}, Triangle(a,b,c)
2. Methods: area(), perimeter(), describe()
3. Color enum: Red, Green, Blue, Custom(String)
4. ColoredShape struct: shape + color
5. Bonus: validation, more shapes

**Key Output**:
```
Circle (r=5): area = 78.54
Rectangle (4x6): area = 24.00
Triangle (3,4,5): area = 6.00
```

---

### e03_option.rs
**Topic**: Option<T>, safe operations, method chains
**Difficulty**: ⭐⭐ (Intermediate)
**Time**: 45-60 minutes
**Learning Objectives**:
- Work with Option<T> for optional values
- Use common methods: unwrap, unwrap_or, map, and_then
- Pattern match on Option
- Chain operations safely

**Tasks**:
1. find_user() → Option<&User>
2. get_user_by_id() → Option<User>
3. safe_divide() → Option<i32>
4. parse_number() → Option<i32>
5. split_name() → Option<(&str, &str)>
6. safe_sqrt() → Option<f64>
7. find_max() → Option<i32>
8. parse_and_check() → Option<i32> with chaining

**Key Output**:
```
Found: User { id: 1, name: "Alice", ... }
10 / 2 = 5
Cannot divide by zero
sqrt(16) = 4.0
Max of [3, 1, 4, 1, 5, 9, 2, 6] is 9
```

---

### e04_pattern_matching.rs
**Topic**: Pattern matching, destructuring, guards, if let/while let
**Difficulty**: ⭐⭐⭐ (Advanced)
**Time**: 60-90 minutes
**Learning Objectives**:
- Exhaustive pattern matching with match
- Destructuring in match arms
- Match guards (if conditions)
- if let and while let shorthands
- Nested patterns

**Tasks**:
1. Event enum: Click{x,y}, KeyPress(char), Quit, WindowResize(u32, u32)
2. handle_event() with full pattern matching
3. handle_click() using if let
4. describe_location() using match guards (quadrants)
5. TrainingStatus enum: NotStarted, InProgress, Completed, Failed
6. display() method with pattern matching
7. is_complete(), current_progress() methods
8. Message enum with nested patterns
9. process_events() using while let

**Key Output**:
```
Clicked at (10, 20)
First quadrant: (3, 4)
Epoch 5/100 - Loss: 0.42
Training not started
```

---

### e05_modeling_challenge.rs ⭐ (CAPSTONE)
**Topic**: Integration—structs, enums, methods, pattern matching
**Difficulty**: ⭐⭐⭐⭐ (Advanced+)
**Time**: 90-120 minutes
**Learning Objectives**:
- Build a real-world ML system
- Model state machines with enums
- Struct composition
- Complete impl implementations
- Understand practical type safety

**Tasks**:
1. Dataset struct: name, size_mb, num_samples
2. ModelConfig struct: name, learning_rate, batch_size, num_epochs
3. TrainingMetrics struct: epoch, loss, accuracy, batches_processed
4. TrainingStatus enum:
   - NotStarted
   - InProgress{current_metrics, elapsed_secs}
   - Completed{final_metrics, model_path, total_time_secs}
   - Failed{error, last_metrics}
5. Pipeline struct: dataset, config, status
6. Implement state transitions: start_training(), step(), complete(), fail()
7. Simulate training loop (epoch progression, loss decay, accuracy improvement)

**Key Output**:
```
=== ML Pipeline Modeling Challenge ===
Dataset: MNIST (100 MB, 60000 samples)
Config: CNN (lr=0.001, batch_size=32, epochs=100)

=== Starting Training ===
Status: Epoch 1 | Loss: 2.3000 | Acc: 10.0% | Time: 0s
...
Status: Epoch 50 | Loss: 0.1234 | Acc: 87.5% | Time: 500s
...
Complete! Final Acc: 95.2% | Model: ./models/best.bin | Time: 3600s
```

---

## ✅ Solution Files (solutions/ directory)

All solutions compile without warnings and demonstrate best practices.

### s01_structs.rs
**Complete implementation** of Rectangle and User
- Demonstrates impl block organization
- Shows all method forms: &self, &mut self, Self
- Uses field shorthand and update syntax
- ~80 lines of code

### s02_enums.rs
**Complete implementation** of Shape and Color enums
- Tuple, struct, and unit variants
- Pattern matching with match
- Heron's formula for triangle area
- ColoredShape composition
- ~150 lines of code

### s03_option.rs
**Complete implementation** of Option-based safe operations
- find_user(), get_user_by_id() with returns
- safe_divide(), parse_number(), safe_sqrt()
- split_name() with string splitting
- find_max() with iterators
- parse_and_check() with method chaining
- ~200 lines of code

### s04_pattern_matching.rs
**Complete implementation** of pattern matching system
- Event enum with full match handling
- Location description with match guards
- TrainingStatus with state queries
- Message processing with nested patterns
- while let loop implementation
- ~300 lines of code

### s05_modeling_challenge.rs ⭐
**Complete implementation** of ML training pipeline
- Dataset, ModelConfig, TrainingMetrics, TrainingStatus structs/enums
- Pipeline orchestration
- State transitions: NotStarted → InProgress → Completed/Failed
- Simulated training loop with loss decay and accuracy improvement
- Pattern matching for status analysis
- ~400 lines of code

---

## 📊 Content Summary

| File | Type | Length | Focus | Difficulty |
|------|------|--------|-------|------------|
| notes.md | Concepts | ~1000 lines | Deep learning | Intermediate |
| QUICK_REFERENCE.md | Reference | ~400 lines | Syntax | Beginner |
| LEARNING_PATH.md | Guide | ~500 lines | Structure | Self-paced |
| README.md | Navigation | ~250 lines | Overview | Beginner |
| e01_structs.rs | Exercise | ~100 lines | Basics | Beginner |
| e02_enums.rs | Exercise | ~150 lines | Variants | Intermediate |
| e03_option.rs | Exercise | ~150 lines | Safety | Intermediate |
| e04_pattern_matching.rs | Exercise | ~200 lines | Matching | Advanced |
| e05_modeling_challenge.rs | Exercise | ~250 lines | Integration | Advanced+ |
| s01_structs.rs | Solution | ~80 lines | Structs | Beginner |
| s02_enums.rs | Solution | ~150 lines | Enums | Intermediate |
| s03_option.rs | Solution | ~200 lines | Option | Intermediate |
| s04_pattern_matching.rs | Solution | ~300 lines | Patterns | Advanced |
| s05_modeling_challenge.rs | Solution | ~400 lines | Real-world | Advanced+ |

**Total**: ~4000 lines of code + documentation

---

## 🗺️ How to Navigate

### I'm new to Rust
1. Read: `LEARNING_PATH.md` Phase 1
2. Read: `notes.md` "Part 1: Structs"
3. Code: `e01_structs.rs`
4. Verify: `s01_structs.rs`
5. Repeat for Phase 2-5

### I want quick syntax lookup
- Use: `QUICK_REFERENCE.md`
- Bookmark the Python vs Rust tables

### I'm stuck on an exercise
1. Read: relevant notes.md section
2. Read: related QUICK_REFERENCE.md code
3. Check: s0X_solution.rs for hints
4. Try: different approach

### I want the complete picture
1. Read: `README.md` overview
2. Skim: `notes.md` table of contents
3. Reference: `QUICK_REFERENCE.md` while coding

---

## 🎓 Learning Outcomes

After completing this module, you will:

### Knowledge
- [ ] Understand Rust structs vs Python dataclasses
- [ ] Know why enums are more powerful than Python's enum.Enum
- [ ] Grasp Option<T> as null-safe replacement for None
- [ ] Comprehend exhaustive pattern matching benefits
- [ ] See how Rust type system prevents bugs

### Skills
- [ ] Write structs with multiple impl blocks
- [ ] Implement methods: &self, &mut self, Self
- [ ] Create associated functions (::new(), etc.)
- [ ] Define enums with rich variant types
- [ ] Use Option methods: map, and_then, unwrap_or
- [ ] Write exhaustive match expressions
- [ ] Use match guards for conditional patterns
- [ ] Apply if let and while let shorthands
- [ ] Build state machines with enums

### Confidence
- [ ] Can read Rust code using these patterns
- [ ] Know which tool to use (struct vs enum vs Option)
- [ ] Can model ML systems in Rust
- [ ] Understand compiler error messages
- [ ] Feel comfortable with type safety

---

## 🚀 Recommended Schedule

**Week 1** (5 days, ~6-8 hours)
- **Day 1 (Morning-Afternoon)**: notes.md Phase 1 + e01_structs.rs
- **Day 2 (Morning-Afternoon)**: notes.md Phase 2 + e02_enums.rs
- **Day 3 (Morning-Afternoon)**: notes.md Phase 3 + e03_option.rs
- **Day 4 (Morning-Afternoon)**: notes.md Phase 4 + e04_pattern_matching.rs
- **Day 5 (Full Day)**: e05_modeling_challenge.rs (capstone)

**Follow-up** (Days 6+)
- Bonus challenges from each exercise
- Read your own project code using these patterns
- Start Module 04: Error Handling with Result<T, E>

---

## 🔗 File Dependencies

```
notes.md (foundational reading)
  ├─→ e01_structs.rs (builds understanding)
  ├─→ e02_enums.rs
  ├─→ e03_option.rs
  ├─→ e04_pattern_matching.rs
  └─→ e05_modeling_challenge.rs (capstone - uses all)

QUICK_REFERENCE.md (lookup while coding)
  ├─→ Supports any exercise
  └─→ Python vs Rust comparisons

LEARNING_PATH.md (structure and guidance)
  └─→ Daily breakdown of above

All exercises → corresponding solutions for verification
```

---

## ✨ Special Features

### For Python ML Engineers
- Every major concept compared to Python equivalents
- ML-specific examples (TrainingStatus, Pipeline)
- Real-world use cases throughout

### For Self-Learners
- Clear progression from simple → complex
- TODO markers guide implementation
- Self-assessment checkpoints
- Bonus challenges for extension

### For Reference
- Syntax quick reference
- Pattern lookup tables
- Common mistakes
- Solution implementations

---

## 📞 Quick Answer Questions

**Q: Where do I start?**
A: `LEARNING_PATH.md` if you prefer structure, or `notes.md` + `e01_structs.rs` if you jump in

**Q: How long does this take?**
A: ~5-8 hours (exercises) + ~2-3 hours (reading) = 1 week, 5-6 hours/day

**Q: Can I skip exercises?**
A: No. Reading without coding doesn't work. Do all 5.

**Q: What if I get stuck?**
A: Read QUICK_REFERENCE.md, then check the solution, then try again

**Q: Are these exercises realistic?**
A: Yes, especially e05. The ML pipeline is a real pattern you'll use.

**Q: What comes next?**
A: Module 04 (Error Handling with Result<T, E>)

---

## 📝 Notes

- All solutions compile without warnings
- Exercises use `todo!()` to mark where you write code
- No external dependencies (just Rust std library)
- Compatible with Rust 2021 edition and later

---

**Total Content**: 4000+ lines of code and documentation | **Estimated Time**: 1 week | **Difficulty**: Beginner → Advanced

You're well-equipped. Let's learn! 🦀
