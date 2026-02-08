# Module 02: Ownership and Borrowing - START HERE!

Welcome! This is the most important module in your Rust journey. 

**Ownership is the concept that makes Rust unique and is the biggest mental shift from Python.**

## Quick Start (5 minutes)

1. **You are here**: Reading this file
2. **Next**: Read `/notes.md` (the comprehensive guide)
3. **Then**: Do exercises in order: e01 → e02 → e03 → e04 → e05
4. **Reference**: Keep `QUICK_REFERENCE.md` open while coding
5. **Check work**: Look at solutions when stuck

## What's Included?

### Documentation (Read These First)
- **notes.md** — Complete theory with Python comparisons (START HERE!)
- **README.md** — Learning path and guidance
- **QUICK_REFERENCE.md** — Keep this handy while coding
- **STRUCTURE.md** — Complete overview of the module

### Practice Exercises (Do These in Order)
1. **e01_ownership.rs** — Learn ownership basics (10 exercises)
2. **e02_references.rs** — Master borrowing (12 exercises)
3. **e03_slices.rs** — Use slices effectively (12 exercises)
4. **e04_strings.rs** — Master String vs &str (12 exercises)
5. **e05_ownership_challenge.rs** — Integrate all concepts (5 challenges)

### Solutions (Check When Stuck)
- **solutions/e01_ownership.rs** — Fully explained solutions
- **solutions/e02_references.rs** — Fully explained solutions
- **solutions/e03_slices.rs** — Fully explained solutions
- **solutions/e04_strings.rs** — Fully explained solutions
- **solutions/e05_ownership_challenge.rs** — Complete implementations

## The Path Forward

### Phase 1: Understand (60-90 minutes)
Read `notes.md` completely. Don't rush. This is where you build your mental model.

Key sections:
- Stack vs Heap
- The Three Ownership Rules
- Move Semantics (Rust vs Python)
- Borrowing Rules
- String vs &str (biggest confusion point)

### Phase 2-6: Practice (2.5-4 hours total)
Work through exercises e01-e05 in order.

For each exercise:
1. Read the exercise file
2. Try to fix the code yourself
3. Look at the solution when stuck
4. **Read the explanation comments** — this is where you learn WHY

### Phase 7: Reference (Ongoing)
Keep `QUICK_REFERENCE.md` open while coding. It has decision trees and error decodings.

## Key Concepts in One Sentence Each

- **Ownership**: Each value has one owner; when owner goes out of scope, value is dropped
- **Move**: When you assign a non-Copy value, ownership transfers and the old variable becomes invalid
- **Copy**: Stack-allocated types are duplicated on assignment (like i32)
- **Borrow**: Temporarily lend a value using & (immutable) or &mut (mutable)
- **Rule 1**: Multiple immutable references OR one mutable reference, but not both
- **&str**: Borrows string data (use in function parameters, more flexible than &String)
- **String**: Owns string data (use when you need to create or modify strings)
- **Slice**: Zero-cost reference to part of a collection (&[T], &str)

## Common Confusion Points

**"Why can't I use a value after assigning it?"**
→ Because it moved. Use borrowing instead: `let r = &s;` not `let s2 = s;`

**"Why do I have to write &mut everywhere?"**
→ Because Rust makes mutation explicit. You see exactly what functions can modify.

**"What's the difference between String and &str?"**
→ String owns (heap), &str borrows (points to existing data). Use &str in function signatures.

**"How does the compiler prevent bugs I never hit in Python?"**
→ Python has a garbage collector. Rust uses compile-time ownership tracking. Rust prevents data races, use-after-free, and dangling references before your code even runs.

## Timeline Expectations

- **If ownership clicks immediately**: 4-5 hours total
- **If it takes time to sink in**: 5-7 hours total
- **Either way**: It's the most important time investment in learning Rust

## Pro Tips

1. **Lean on the compiler** — It's not mean, it's preventing bugs
2. **Read error messages carefully** — They're incredibly specific
3. **Ask "who owns what?" before coding** — This guides your design
4. **Borrow by default** — Only take ownership when necessary
5. **Use &str not &String** — More flexible for parameters
6. **Use &[T] not &Vec<T>** — More flexible for parameters
7. **Don't fight the compiler** — If it won't compile, there's a good reason

## After This Module

You'll understand:
- Why Rust is memory-safe without a garbage collector
- How to design functions and structs that respect ownership
- Why &str is better than &String in signatures
- How slices give you zero-cost abstractions
- The real power of borrowing

Then you're ready for:
- Module 03: Lifetimes (explicit lifetime annotations)
- Module 04: Smart Pointers (Box, Rc, RefCell)
- Module 05: Traits (polymorphism built on ownership)

## You've Got This!

Ownership is hard, but it's the key to understanding Rust. Every frustration is you learning to write safer code.

**Start with notes.md and take your time.**

---

Next: Open `/notes.md` and start reading. Come back here if you get confused.
