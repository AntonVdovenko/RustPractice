# Module 03: Structured Learning Path

## For Python ML Engineers

This document maps your Python knowledge to Rust concepts and guides you through this module systematically.

---

## Your Background → Rust Concepts

### Coming from Python ML, you know:

| Python Concept | Rust Equivalent | Key Difference |
|---|---|---|
| `dataclass` / `NamedTuple` | `struct` | Rust structs are stricter; all fields required |
| Class with `__init__` and methods | `struct` + `impl` block | Rust separates data (struct) from behavior (impl) |
| `@staticmethod` | Associated function (`::`) | Same pattern, called with `::` not `.` |
| `@property` | Getter methods | Rust doesn't have properties; use methods instead |
| `enum.Enum` from enum module | `enum` | Rust enums can hold data—vastly more powerful! |
| `None` / `Optional` | `Option<T>` | `None` becomes `Option::None`; type-safe |
| `if-elif-else` | `match` | Rust's `match` is exhaustive—compiler ensures all cases |
| `try-except` | `Result<T, E>` | For next module! Errors as values, not exceptions |

---

## Phase 1: Structs (Day 1)

### What You're Learning
- How to organize data in Rust (unlike Python's flexible objects)
- The philosophy: data + behavior separated

### Your Path

1. **Read**: `notes.md` sections "Part 1: Structs" + "Part 2: Methods"
   - Focus on: struct definition, instantiation, `.impl` blocks
   - Compare: Python dataclass vs Rust struct
   - Key insight: Why all fields are required in Rust

2. **Code**: `exercises/e01_structs.rs`
   - Start with TODOs 1-3: Define structs
   - Implement basic methods (impl block)
   - Use derive macros: `#[derive(Debug, Clone)]`
   - **Estimated time**: 30-45 minutes

3. **Verify**: Run `solutions/s01_structs.rs` to see the pattern
   - Observe how Rectangle/User are structured
   - Notice the multiple impl blocks
   - Try modifying and recompiling

### Success Criteria
- [ ] Rectangle compiles with area() and perimeter() methods
- [ ] User has is_adult() and description() methods
- [ ] You understand `&self`, `&mut self`, and `Self`
- [ ] Derive macros enable Debug printing

---

## Phase 2: Enums (Day 2)

### What You're Learning
- How to represent multiple states/variants
- Variants can carry data (Python's enum.Enum cannot)
- This is Rust's "killer feature" for type safety

### Your Path

1. **Read**: `notes.md` sections "Part 4: Enums" + "Rust vs Python Enums"
   - This section is CRUCIAL—read it carefully
   - Understand why Rust enums are superior
   - See real ML examples (TrainingStatus)

2. **Code**: `exercises/e02_enums.rs`
   - Define Shape enum (Circle, Rectangle, Triangle)
   - Implement area() method with match
   - Create Color enum and compose them
   - **Estimated time**: 45-60 minutes

3. **Verify**: Run `solutions/s02_enums.rs`
   - See how match expressions work
   - Observe Heron's formula for triangle area
   - Notice how each variant can have different data

### Success Criteria
- [ ] Shape enum compiles with all three variants
- [ ] area() method returns correct values (including Heron's formula)
- [ ] You can compose Shape + Color into ColoredShape
- [ ] You understand why tuple vs struct variants matter

---

## Phase 3: Option<T> (Day 3)

### What You're Learning
- The most important enum: `Option<T>`
- How Rust makes None/null explicit and safe
- Common methods: unwrap, unwrap_or, map, and_then

### Your Path

1. **Read**: `notes.md` sections "Part 5: Option<T>"
   - Understand the problem with Python's None
   - See how Option forces you to handle both cases
   - Study all the methods: unwrap, unwrap_or, map, and_then

2. **Code**: `exercises/e03_option.rs`
   - Implement find_user() returning Option<&User>
   - Implement safe_divide() with division by zero check
   - Practice parse_number() and safe_sqrt()
   - Use map() and and_then() for chaining
   - **Estimated time**: 45-60 minutes

3. **Verify**: Run `solutions/s03_option.rs`
   - See how find() method chains work
   - Observe unwrap_or() as alternative to match

### Success Criteria
- [ ] find_user() compiles and returns Option
- [ ] safe_divide() handles zero correctly
- [ ] You can chain operations with map() and and_then()
- [ ] You prefer unwrap_or() over panicking with unwrap()

---

## Phase 4: Pattern Matching (Day 4)

### What You're Learning
- The core of Rust: exhaustive pattern matching
- Destructuring in match arms
- Match guards for conditional patterns

### Your Path

1. **Read**: `notes.md` sections "Part 6: Pattern Matching"
   - Study all pattern types: literals, ranges, enums, structs, tuples
   - Understand match guards (if conditions)
   - Learn if let and while let shorthands

2. **Code**: `exercises/e04_pattern_matching.rs`
   - Define Event enum with Click, KeyPress, Quit, Resize
   - Implement handle_event() with full pattern matching
   - Use match guards for Point location (quadrants)
   - Implement ML TrainingStatus (InProgress, Completed, Failed)
   - Use if let and while let
   - **Estimated time**: 60-90 minutes

3. **Verify**: Run `solutions/s04_pattern_matching.rs`
   - See how nested patterns work
   - Observe guard syntax in practice
   - Notice TrainingStatus with real ML data

### Success Criteria
- [ ] Event matching is exhaustive (no missing cases)
- [ ] Match guards work for location/quadrant detection
- [ ] You prefer match guards over nested if statements
- [ ] if let feels natural for single patterns

---

## Phase 5: Capstone Challenge (Day 5)

### What You're Learning
- Integration: structs + enums + methods + pattern matching
- Real-world ML pipeline modeling
- State machines in Rust

### Your Path

1. **Read**: `notes.md` "Key Takeaways for Python ML Engineers"
   - Reinforces how your background applies

2. **Code**: `exercises/e05_modeling_challenge.rs`
   - Model Dataset and ModelConfig structs
   - Create TrainingStatus enum with rich variants
   - Build Pipeline struct orchestrating everything
   - Implement state transitions (NotStarted → InProgress → Completed/Failed)
   - Simulate training loop
   - **Estimated time**: 90-120 minutes

3. **Verify**: Run `solutions/s05_modeling_challenge.rs`
   - This is the full picture—see everything integrated
   - Observe how real ML systems are modeled
   - Understand why Rust's type system helps here

### Success Criteria
- [ ] Pipeline transitions through all states correctly
- [ ] TrainingMetrics are captured during training
- [ ] Pattern matching handles all status cases
- [ ] You can see this applied to your ML projects

---

## Daily Schedule Suggestion

### Day 1: Structs
- Morning: Read notes.md (Part 1-2)
- Afternoon: Code e01_structs.rs
- Evening: Review s01_structs.rs and experiment

### Day 2: Enums
- Morning: Read notes.md (Part 4, Rust vs Python Enums)
- Afternoon: Code e02_enums.rs
- Evening: Review s02_enums.rs and calculate more shapes

### Day 3: Option
- Morning: Read notes.md (Part 5)
- Afternoon: Code e03_option.rs
- Evening: Chain more Option operations

### Day 4: Pattern Matching
- Morning: Read notes.md (Part 6)
- Afternoon: Code e04_pattern_matching.rs
- Evening: Add more Event types

### Day 5: Capstone
- Morning: Code e05_modeling_challenge.rs
- Afternoon: Extend with more TrainingStatus variants
- Evening: Plan your own ML project in Rust

---

## Self-Assessment Checkpoints

### After Phase 1 (Structs)
Ask yourself:
- Can I explain the difference between a struct and a Python dataclass?
- Do I understand why `&self`, `&mut self`, and `self` matter?
- Can I write an associated function?

### After Phase 2 (Enums)
Ask yourself:
- Why are Rust enums more powerful than Python's enum.Enum?
- Can I implement a method on an enum using match?
- How would I model my ML pipeline with enums?

### After Phase 3 (Option)
Ask yourself:
- Why is `None` an error in Python but not in Rust?
- When would I use map() vs and_then()?
- What's the benefit of returning Option vs raising an exception?

### After Phase 4 (Pattern Matching)
Ask yourself:
- Why is exhaustive matching important?
- How do match guards replace nested if statements?
- When should I use if let vs match?

### After Phase 5 (Capstone)
Ask yourself:
- Could I model an ML training pipeline in production Rust code?
- How does the type system prevent state machine bugs?
- What would I do next to make Pipeline production-ready?

---

## Bonus Extensions

### After completing Phase 1
- Add a Box3D struct with volume() method
- Implement a Rectangle::scale() method
- Create a User::update_email() method

### After completing Phase 2
- Add more Shape variants: Ellipse, Pentagon
- Implement Shape::smallest_bounding_circle()
- Add a validate_triangle() method

### After completing Phase 3
- Implement get_users_older_than(age: u32) using filter and Option
- Chain find_user() → parse_email() → validate_email()
- Create a find_first_valid() function

### After completing Phase 4
- Add more Event variants: Scroll, Hover, Drag
- Create nested enums: UI { element: UIElement, event: Event }
- Implement a state machine transition validator

### After completing Phase 5
- Add checkpointing: save/load Pipeline state
- Implement learning rate scheduling as an enum
- Create a distributed training status variant

---

## Common Struggles (and How to Overcome Them)

### "I keep forgetting to handle all match arms"
**This is GOOD!** The compiler is catching bugs.
- **Tip**: Don't fight it—use the compiler as your teacher
- Start with `_ => panic!("Unhandled case")` then fill it in

### "Option methods are confusing"
**Start simple**:
1. First: Use `match` for all Option operations
2. Then: Learn `unwrap_or()`
3. Finally: Master `map()` and `and_then()`

### "Why can't I just use if-else?"
**Because Rust won't let you**:
- This is feature, not a bug
- The compiler catches missing cases
- Your Python code probably has hidden bugs from this

### "Enums seem overkill"
**Wait until Phase 5**:
- See how enums model state machines
- Realize you can't accidentally go from Completed → InProgress
- Thank Rust for preventing impossible states

---

## ML Engineer's Perspective

### Why This Matters for ML
1. **Structs** = Your Dataset, Model, Config objects
2. **Enums** = Training states (NotStarted, InProgress, Completed, Failed)
3. **Option<T>** = Optional parameters, safe lookups
4. **Pattern Matching** = Safe status checking, avoiding bugs
5. **Impl Methods** = Operations on your data (training loop, inference)

### Real ML Use Cases
- **Computer Vision**: Image structs with validation via enum states
- **NLP**: Training status with real-time loss tracking via enums
- **Reinforcement Learning**: Episode states as enum variants
- **Data Pipeline**: Dataset validation using Option and Result
- **Model Registry**: Safe model lookup with Option

---

## Next Steps After Module 03

When you complete this module, you're ready for:

### Module 04: Error Handling with Result<T, E>
- Like Option but for errors, not just absence
- Try patterns and the `?` operator
- Converting between Result and Option

### Module 05: Traits
- Abstract behavior like Python's protocols/interfaces
- Generics with trait bounds
- Implement Display, Debug, Clone for your types

### Module 06: Lifetimes
- Why borrowed references have annotations
- Safe references in complex scenarios
- The secret behind Rust's memory safety

---

## Resources in This Module

| File | Purpose | When to Use |
|------|---------|------------|
| `notes.md` | Deep learning, concepts | Starting each phase |
| `QUICK_REFERENCE.md` | Syntax and patterns | During coding (reference) |
| `exercises/eXX.rs` | Learn by doing | Main coding time |
| `solutions/sXX.rs` | See solutions | When stuck or verifying |
| `README.md` | Big picture navigation | Orientation |

---

## Your Success Metrics

### Knowledge
- [ ] Can explain structs, enums, Option, pattern matching to a Python developer
- [ ] Understand the "why" behind Rust design (not just syntax)
- [ ] Can reason about type safety benefits

### Skills
- [ ] Write structs with multiple impl blocks
- [ ] Model states as enums with data
- [ ] Use Option methods correctly
- [ ] Write exhaustive pattern matches
- [ ] Build small ML systems with these patterns

### Confidence
- [ ] Feel comfortable reading Rust code using these patterns
- [ ] Know when to reach for each tool
- [ ] Can debug common mistakes

---

## Final Wisdom

Rust requires you to be explicit about your data and its states. This feels annoying at first (especially from Python), but it's the source of Rust's power. By the end of this module, you'll understand why the compiler's "complaints" are actually helping you avoid bugs.

Your Python ML background gives you intuition about data and states. Rust's type system lets you **encode those intuitions directly into code**, so the compiler can verify them.

That's the real power of this module.

**You've got this!** 🦀

---

*Estimated total time: 5 days of active learning (6-8 hours total)*
*Each phase builds on the last; don't skip ahead*
