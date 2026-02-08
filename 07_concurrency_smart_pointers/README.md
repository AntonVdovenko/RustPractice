# Module 07: Concurrency & Smart Pointers

## Overview

This module covers Rust's sophisticated approach to memory management through smart pointers and fearless concurrency. As a Python ML Engineer, you'll find these concepts both familiar (Rust has reference counting like Python!) and dramatically different (Rust enforces thread safety at compile time, unlike Python's GIL).

## File Structure

```
07_concurrency_smart_pointers/
├── notes.md                          # Comprehensive learning materials
├── README.md                         # This file
├── exercises/                        # Exercise files (code-along templates)
│   ├── e01_box.rs                   # Box<T> - recursive types & trait objects
│   ├── e02_rc_refcell.rs            # Rc<RefCell<T>> - shared mutable state
│   ├── e03_threads.rs               # Threads - basic multi-threading
│   ├── e04_channels.rs              # Channels - message passing
│   └── e05_shared_state.rs          # Arc<Mutex<T>> - thread-safe shared state
└── solutions/                        # Complete working solutions
    ├── s01_box.rs
    ├── s02_rc_refcell.rs
    ├── s03_threads.rs
    ├── s04_channels.rs
    └── s05_shared_state.rs
```

## How to Use This Module

### 1. Read the Notes
Start with `notes.md` for comprehensive explanations of:
- Smart pointers (Box, Rc, RefCell, Arc)
- Concurrency fundamentals
- Comparison to Python's approach
- When to use each pattern

### 2. Work Through Exercises
Each exercise file is designed for learning. They include:
- Code-along templates with explanatory comments
- Step-by-step builds of increasingly complex patterns
- Challenge exercises at the end of each file

**To run an exercise:**
```bash
rustc exercises/e01_box.rs -o /tmp/e01_box && /tmp/e01_box
```

### 3. Check Solutions
If you get stuck, refer to the solutions in `solutions/`. Each solution includes:
- All challenge exercise implementations
- Properly working code that compiles and runs
- Comments explaining key patterns

**To run a solution:**
```bash
rustc solutions/s01_box.rs -o /tmp/s01_box && /tmp/s01_box
```

## Module Learning Path

### Part 1: Smart Pointers (Single-threaded)
1. **Exercise e01_box.rs** - Learn Box for recursive types
   - Linked lists
   - Binary trees
   - Trait objects
   - Dynamic dispatch

2. **Exercise e02_rc_refcell.rs** - Learn Rc<RefCell<T>> for shared mutable data
   - Reference counting (Rc)
   - Interior mutability (RefCell)
   - Building graphs and trees with shared references
   - Observer pattern
   - Runtime borrow checking

### Part 2: Concurrency Foundations
3. **Exercise e03_threads.rs** - Learn basic threading
   - Spawning threads (std::thread::spawn)
   - Moving data into threads (move closures)
   - JoinHandle for collecting results
   - Parallel mapping (ML-relevant)
   - Thread pools
   - Chunk processing for data parallelism

4. **Exercise e04_channels.rs** - Learn message passing
   - mpsc::channel (multi-producer, single-consumer)
   - Unbuffered and buffered channels
   - Work distribution patterns
   - Pipelines
   - Non-blocking receive

### Part 3: Shared State Concurrency
5. **Exercise e05_shared_state.rs** - Learn Arc<Mutex<T>> for thread-safe shared state
   - Mutex<T> for protecting data
   - Arc<T> for shared ownership across threads
   - Combined Arc<Mutex<T>> pattern
   - Concurrent counters and accumulators
   - Word frequency counter (ML-relevant batch processing)
   - Bank account simulation (understanding atomicity)
   - Deadlock avoidance
   - RwLock for read-write locking

## Key Concepts Summary

### Smart Pointers (Single-threaded)
| Pointer | Use Case | Thread-safe? | Mutable? |
|---------|----------|-------------|----------|
| `Box<T>` | Recursive types, trait objects | N/A | Yes |
| `Rc<T>` | Shared immutable data | No | No |
| `RefCell<T>` | Runtime borrow checking | No | Yes (interior mut) |
| `Rc<RefCell<T>>` | Shared mutable data | No | Yes |

### Concurrency (Multi-threaded)
| Pattern | Use Case | Safety |
|---------|----------|--------|
| Threads | Parallel execution | Compiler-checked at compile time |
| Channels | Message passing | Type-safe message passing |
| Mutex<T> | Shared state protection | Runtime lock-based |
| Arc<T> | Shared ownership | Atomic reference counting |
| Arc<Mutex<T>> | Thread-safe shared state | Safe + synchronized |

## Comparison to Python

### Reference Counting
**Python:**
```python
# Automatic, implicit reference counting
obj = {"value": 1}
obj2 = obj  # Same object, reference count = 2
# Python GC automatically frees when count = 0
```

**Rust:**
```rust
use std::rc::Rc;
let obj = Rc::new(1);
let obj2 = Rc::clone(&obj);  // Explicit cloning, reference count = 2
// Rust automatically frees when Rc count = 0
```

### Shared Mutable State
**Python:**
```python
# Objects are mutable by default
import threading
counter = {"value": 0}

def increment():
    counter["value"] += 1  # Access through mutable reference

threading.Thread(target=increment).start()
# GIL makes this safe but slow (only one thread runs at a time)
```

**Rust:**
```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let counter_clone = Arc::clone(&counter);

thread::spawn(move || {
    *counter_clone.lock().unwrap() += 1;
});
// Truly parallel but requires explicit synchronization
```

### Concurrency Safety
**Python:**
- GIL prevents data races but limits parallelism
- You must use `threading.Lock` manually for shared state
- Race conditions are possible if you don't use locks

**Rust:**
- Compiler prevents data races at compile time
- If it compiles, you have no data races
- True parallelism with guaranteed safety

## Challenge Exercises

### For Each Module:

**e01_box.rs challenges:**
1. Implement `pop()` on linked list
2. Implement `to_vec()` to flatten list into vector
3. Add `contains()` method to tree search
4. Create `Square` shape implementing trait
5. Add `max_height()` to Shape trait

**e02_rc_refcell.rs challenges:**
1. Implement BFS path finding in graph
2. Implement `remove_neighbor()` edge removal
3. Demonstrate runtime borrow checking panic
4. Add `clear_observers()` to Subject
5. Build LinkedListNode with RefCell<T>

**e03_threads.rs challenges:**
1. Implement `sum_parallel()` with thread pool
2. Build a proper TaskPool struct with work distribution
3. Write `time_execution()` wrapper
4. Create threads with stop signals (using channels)
5. Benchmark sequential vs parallel processing

**e04_channels.rs challenges:**
1. Build a rate limiter using channels
2. Create a message router dispatching to different channels
3. Implement timeout wrapper for recv()
4. Build an actor-style system with mailboxes
5. Implement work stealing from a shared queue

**e05_shared_state.rs challenges:**
1. Build a thread-safe cache with get/set/clear
2. Use RwLock for read-write locking pattern
3. Implement barrier synchronization
4. Build a work queue with task distribution
5. Benchmark word frequency with different thread counts

## Performance Considerations

### Smart Pointers
- **Box**: Zero-cost abstraction, just a pointer
- **Rc**: Small overhead (reference count management)
- **RefCell**: Zero cost if no panics (only checks at access time)
- **Arc**: Slightly more expensive than Rc (atomic operations)

### Concurrency
- **Threads**: Creation overhead, context switching cost
- **Channels**: Safe but higher latency than shared memory
- **Mutex**: Lock contention can be a bottleneck
- **RwLock**: Better for read-heavy workloads

For ML workloads:
- Use channels for decoupled processing pipelines
- Use Arc<Mutex<T>> only when necessary for shared state
- Prefer work distribution via channels or thread pools

## Running the Code

### Prerequisite: Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Compile and Run
```bash
# Run an exercise
rustc exercises/e01_box.rs -o /tmp/e01_box && /tmp/e01_box

# Run a solution
rustc solutions/s01_box.rs -o /tmp/s01_box && /tmp/s01_box

# Or use Cargo (if in a project)
cargo run --example e01_box
```

### Release Build (Optimized)
```bash
rustc -O solutions/s05_shared_state.rs -o /tmp/s05 && /tmp/s05
```

## Debugging Tips

### Compiler Errors
The Rust compiler is your friend! It gives detailed error messages. Key messages to understand:
- "cannot move out of" - ownership violation
- "cannot borrow as mutable" - borrowing rules violation
- "does not implement Send" - not thread-safe
- "guard must be held" - Mutex lock not acquired

### Runtime Errors
- `panicked with 'already borrowed mutably'` - RefCell violation
- Deadlock (program hangs) - locks acquired in wrong order
- `thread 'main' panicked` - thread panicked or poisoned Mutex

### Profiling
```bash
# Use Flamegraph for profiling
cargo install flamegraph
cargo flamegraph --example=s05_shared_state
```

## Next Steps

After completing this module:
1. **Module 08**: Error Handling - handling failures gracefully
2. **Module 09**: Testing - writing tests for concurrent code
3. **Module 10**: Advanced Patterns - trait objects, custom iterators

## Resources

- [The Rust Book - Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [The Rust Book - Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [Rust API Documentation](https://docs.rs/)
- [Fearless Concurrency Blog](https://blog.rust-lang.org/2015/04/10/fearless-concurrency.html)

## Notes for ML Engineers

### Parallelizing Data Processing
```rust
// Common pattern: process data in parallel batches
let data = vec![/* large dataset */];
let num_threads = 4;
let chunk_size = (data.len() + num_threads - 1) / num_threads;

let mut handles = vec![];
for chunk in data.chunks(chunk_size) {
    let chunk = chunk.to_vec();
    let handle = thread::spawn(move || {
        // Process chunk (e.g., inference, feature extraction)
        process(chunk)
    });
    handles.push(handle);
}

let results: Vec<_> = handles.into_iter()
    .map(|h| h.join().unwrap())
    .collect();
```

### Avoiding GIL Like Limitations
Unlike Python, Rust has true parallelism. But remember:
- Channels have overhead - only use if computation >> communication
- Mutex contention is the real bottleneck
- Try to minimize time holding locks
- Consider lock-free designs with channels

### Thread Pools for Work Distribution
For ML inference servers:
```rust
// Use channels to distribute work
let (tx, rx) = mpsc::channel();
for _ in 0..num_workers {
    let rx = /* shared rx */;
    thread::spawn(move || {
        while let Ok(request) = rx.recv() {
            let response = process_inference(request);
            // Send response back
        }
    });
}
```

Happy learning! These concepts are fundamental to writing safe, fast, parallel Rust code.
