# Module 07: Concurrency & Smart Pointers

## Overview

This module covers Rust's sophisticated approach to memory management through smart pointers and fearless concurrency. Coming from Python, you'll find these concepts both familiar (Rust has reference counting like Python!) and dramatically different (Rust enforces thread safety at compile time, unlike Python's GIL).

---

## Part 1: Smart Pointers

Smart pointers are data structures that act like pointers but with additional metadata and capabilities. They enable patterns that would be impossible with regular references.

### 1.1 Box<T> — Heap Allocation

**What it is:** A smart pointer that allocates data on the heap and owns it exclusively.

**Key characteristics:**
- Allocates data on the heap (vs. stack for local variables)
- Single ownership — no sharing
- Zero-cost abstraction — compiles down to a raw pointer
- Automatically frees memory when dropped

**When to use:**

1. **Recursive types** — You cannot define a recursive struct with a member of its own type because the compiler can't know the size. Box has a fixed size (a pointer), so it works:

```rust
// ❌ Cannot do this — infinite size!
// struct Node {
//     value: i32,
//     next: Node,  // ERROR: recursive type has infinite size
// }

// ✅ But this works — Box is a fixed-size pointer
struct Node {
    value: i32,
    next: Option<Box<Node>>,
}
```

2. **Large data types** — When you want to move data without copying it:

```rust
let large_data = Box::new([0i32; 1_000_000]);  // Heap allocation
let boxed = large_data;  // Move (cheap!) vs. copying 4MB
```

3. **Trait objects** — To erase the concrete type and work with a common interface:

```rust
trait Drawable {
    fn draw(&self);
}

struct Circle;
struct Square;

impl Drawable for Circle { /* ... */ }
impl Drawable for Square { /* ... */ }

// Trait object — works with any type implementing Drawable
let shapes: Vec<Box<dyn Drawable>> = vec![
    Box::new(Circle),
    Box::new(Square),
];

for shape in shapes {
    shape.draw();  // Dynamic dispatch at runtime
}
```

**Comparison to Python:**
Python doesn't expose heap/stack distinction to you — everything goes on the heap anyway. Box is useful when you need to control memory layout for performance or to work with recursive types.

**Deref coercion:** Box implements `Deref`, so you can use it like a reference:

```rust
let boxed = Box::new(5);
println!("{}", *boxed);  // Dereference explicitly
println!("{}", boxed);   // Or Deref coercion does it for you
```

---

### 1.2 Rc<T> — Reference Counting (Single-threaded Shared Ownership)

**What it is:** A smart pointer that allows multiple ownership of the same data through reference counting.

**Key characteristics:**
- Reference counting: tracks how many `Rc` pointers own the data
- When the last `Rc` is dropped, the data is freed
- **Single-threaded only** — not thread-safe
- Immutable by default — you cannot mutate through an `Rc`
- Cheap clones — cloning just increments a counter

**How it works:**

```rust
use std::rc::Rc;

struct Node {
    value: i32,
    next: Option<Rc<Node>>,
}

let node = Rc::new(Node {
    value: 1,
    next: Some(Rc::new(Node {
        value: 2,
        next: None,
    })),
});

// Both point to the same node — the inner Node's reference count is 2
let node_clone = Rc::clone(&node);
println!("{}", Rc::strong_count(&node));  // prints: 2
```

**Comparison to Python:**
Python uses reference counting natively! Every object tracks how many references point to it. `Rc<T>` is Rust's way of doing the same thing. However:

- **Python:** Automatic, implicit, works with objects
- **Rust:** Explicit, opt-in, requires `Rc` annotation, but the compiler checks for you

Python's reference counting is also atomic (safe for threads), which is why Rust has `Arc<T>` for that.

**When to use:**
- Shared immutable data structures (graphs, trees, caches)
- When you need multiple "owners" but don't want to deal with lifetimes
- Single-threaded scenarios only

**Example: Graph with shared nodes**

```rust
use std::rc::Rc;

type NodePtr = Rc<GraphNode>;

struct GraphNode {
    id: usize,
    neighbors: Vec<NodePtr>,
}

let node1 = Rc::new(GraphNode { id: 1, neighbors: vec![] });
let node2 = Rc::new(GraphNode { id: 2, neighbors: vec![Rc::clone(&node1)] });
let node3 = Rc::new(GraphNode { id: 3, neighbors: vec![Rc::clone(&node1), Rc::clone(&node2)] });

// node1 is owned by: node2, node3, and the variable node1
// Safe to access from all three places
```

---

### 1.3 RefCell<T> — Interior Mutability

**What it is:** A smart pointer that allows you to mutate data even when you only have an immutable reference to it. Borrow checking happens at runtime, not compile time.

**Key characteristics:**
- Enables "interior mutability" — mutation through immutable references
- Borrow checking at runtime using `borrow()` and `borrow_mut()`
- Panics if you violate borrow rules at runtime (e.g., multiple mutable borrows)
- Single-threaded only
- Zero cost in the happy path (only panics if you make mistakes)

**Why it exists:**
Sometimes the compiler's borrow checker is too conservative. You *know* you'll never violate borrowing rules, but the compiler can't see that. `RefCell` lets you bypass compile-time checks and pay at runtime instead.

**How it works:**

```rust
use std::cell::RefCell;

let data = RefCell::new(5);

// Immutable borrow (multiple allowed)
let borrow1 = data.borrow();
let borrow2 = data.borrow();
println!("{}", *borrow1);  // 5
drop(borrow1);
drop(borrow2);

// Mutable borrow (only one allowed, and no immutable borrows)
let mut borrow_mut = data.borrow_mut();
*borrow_mut = 10;
println!("{}", *borrow_mut);  // 10
drop(borrow_mut);

// Can read again after mutable borrow is dropped
println!("{}", *data.borrow());  // 10
```

**Panicking on runtime borrow violations:**

```rust
use std::cell::RefCell;

let data = RefCell::new(5);
let borrow1 = data.borrow();
let borrow2 = data.borrow_mut();  // PANIC! Two borrows active
```

**Comparison to Python:**
In Python, *everything* allows interior mutability — you can mutate objects even through immutable references. Rust forces you to be explicit about when you want this behavior. It's a design trade-off: Python is flexible but less safe, Rust is safer by default but lets you opt-in to flexibility.

---

### 1.4 Rc<RefCell<T>> — Shared Mutable State (Single-threaded)

**What it is:** Combining reference counting with interior mutability to enable multiple owners to mutate shared data.

**Key characteristics:**
- Multiple ownership (Rc) + interior mutability (RefCell)
- All `Rc` pointers see the same mutations
- Runtime borrow checking on each access
- Single-threaded only

**This is equivalent to Python's default object behavior!**

In Python:
```python
# Python — objects are mutable by default, multiple references share mutations
node1 = {"value": 1, "neighbors": []}
node2 = {"value": 2, "neighbors": [node1]}  # Shared reference
node1["neighbors"].append(node2)  # Mutation visible through all references
print(node2["neighbors"][0]["neighbors"])  # [{'value': 2, ...}] — mutation visible!
```

In Rust:
```rust
use std::rc::Rc;
use std::cell::RefCell;

struct Node {
    value: i32,
    neighbors: Vec<Rc<RefCell<Node>>>,
}

type NodePtr = Rc<RefCell<Node>>;

let node1: NodePtr = Rc::new(RefCell::new(Node {
    value: 1,
    neighbors: vec![],
}));

let node2: NodePtr = Rc::new(RefCell::new(Node {
    value: 2,
    neighbors: vec![Rc::clone(&node1)],
}));

// Mutate through a shared reference
node1.borrow_mut().neighbors.push(Rc::clone(&node2));

// Mutation visible through all references
println!("{}", node2.borrow().neighbors[0].borrow().neighbors.len());  // 1
```

**When to use:**
- Building graph/tree structures that need shared mutable state
- Observer patterns (multiple listeners sharing a state)
- Single-threaded scenarios where all threads aren't available

---

### 1.5 Deref and Drop Traits

**Deref trait — Custom dereferencing**

The `Deref` trait allows you to define the `*` operator. When you write `*x`, Rust looks for an `impl Deref for X`.

```rust
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

let boxed = MyBox(5);
println!("{}", *boxed);  // Calls deref() — prints 5
```

**Deref coercion:** Rust automatically dereferences when needed:

```rust
fn print_length(s: &str) {
    println!("Length: {}", s.len());
}

let s = Box::new(String::from("hello"));
print_length(&s);  // Rust coerces &Box<String> -> &str automatically
```

**Drop trait — Cleanup code**

The `Drop` trait defines what happens when a value goes out of scope:

```rust
use std::ops::Drop;

struct MyResource {
    name: String,
}

impl Drop for MyResource {
    fn drop(&mut self) {
        println!("Cleaning up resource: {}", self.name);
    }
}

fn main() {
    let resource = MyResource { name: "Database".to_string() };
    // ... use resource ...
}  // drop() is called automatically here
```

This is how smart pointers (Box, Rc, Arc, Mutex) automatically free memory. You rarely implement `Drop` yourself, but understanding it helps you understand ownership.

---

## Part 2: Concurrency

Rust's approach to concurrency is legendary: **"fearless concurrency"**. The compiler prevents entire classes of bugs (data races) at compile time.

### 2.1 Why Rust Concurrency is "Fearless"

**The data race problem:**

A data race occurs when:
1. Two threads access the same memory
2. At least one accesses it mutably
3. There's no synchronization

Data races are undefined behavior in C/C++ — anything can happen. They're security vulnerabilities.

**How Rust prevents data races:**

The same rules that prevent use-after-free and double-free also prevent data races!

- **Ownership:** Each thread can own data exclusively
- **Borrowing rules:** If data is shared, it must be immutable (or protected by a Mutex)
- **Compiler checks:** All checked at compile time, not runtime

Result: **If your Rust program compiles, it's free of data races.**

**Comparison to Python:**

Python's GIL (Global Interpreter Lock) prevents data races by making all Python code single-threaded at the C level. This is safe but slow:

```python
# Python — thread-safe but only one thread runs at a time (GIL)
import threading

counter = 0

def increment():
    global counter
    for _ in range(1_000_000):
        counter += 1

t1 = threading.Thread(target=increment)
t2 = threading.Thread(target=increment)
t1.start()
t2.start()
t1.join()
t2.join()
print(counter)  # Always 2,000,000 (GIL ensures safety, but slow)
```

```rust
// Rust — truly parallel, but you must be explicit about sharing
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let mut handles = vec![];

    for _ in 0..2 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1_000_000 {
                let mut count = counter.lock().unwrap();
                *count += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("{}", *counter.lock().unwrap());  // 2,000,000 — actually parallel!
}
```

---

### 2.2 Threads: std::thread::spawn

**Creating threads:**

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("Hello from thread: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("Hello from main: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap();  // Wait for thread to finish
}
```

**Moving data into threads:**

The closure passed to `spawn` must be `'static` (no dangling references) and move values:

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here's a vector: {:?}", v);  // v is moved into the closure
    });

    // println!("{:?}", v);  // ❌ ERROR: v was moved

    handle.join().unwrap();
}
```

**JoinHandle — Getting results back:**

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        let result = 2 + 2;
        result
    });

    let result = handle.join().unwrap();  // Blocks until thread finishes
    println!("Result: {}", result);  // 4
}
```

---

### 2.3 Message Passing: Channels

**The philosophy:** "Do not communicate by sharing memory; instead, share memory by communicating."

**How channels work:**

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();  // tx = transmitter, rx = receiver

    thread::spawn(move || {
        let msg = String::from("Hello from thread!");
        tx.send(msg).unwrap();  // Send into the channel
    });

    let received = rx.recv().unwrap();  // Block until message arrives
    println!("Got: {}", received);
}
```

**mpsc — Multi-Producer, Single-Consumer:**

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    // Clone the transmitter for multiple producers
    let tx1 = tx.clone();
    let tx2 = tx.clone();

    thread::spawn(move || {
        tx1.send("From thread 1").unwrap();
    });

    thread::spawn(move || {
        tx2.send("From thread 2").unwrap();
    });

    // Iterate over received messages
    for msg in rx.iter() {
        println!("Got: {}", msg);
    }
}
```

**Buffered channels:**

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();  // Unbuffered (sender blocks if receiver isn't ready)
let (tx, rx) = mpsc::sync_channel(5);  // Buffered (sender can send 5 messages before blocking)
```

**When to use channels:**
- Producer-consumer patterns
- Fan-out scenarios (one producer, many consumers)
- Work distribution
- Decoupling threads from each other

---

### 2.4 Shared State: Mutex<T>

**What it is:** A mutual exclusion lock that allows shared mutable access to data.

**How it works:**

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Mutex::new(0);

    let handle = thread::spawn(|| {
        let mut num = counter.lock().unwrap();  // Acquire lock (blocks if locked)
        *num += 1;
    });  // Lock is released when num goes out of scope

    let mut num = counter.lock().unwrap();
    *num += 1;

    handle.join().unwrap();

    println!("Result: {}", *counter.lock().unwrap());  // 2
}
```

**Important:** Mutex does *not* give you atomicity across multiple operations. This example has a race condition:

```rust
// ❌ RACE CONDITION!
let mut count = counter.lock().unwrap();
if *count < 5 {  // Thread A checks: count == 4
    *count += 1;  // Thread B increments: count == 5
}  // Thread A increments: count == 6 (expected 5!)
```

You must hold the lock for the entire operation.

---

### 2.5 Arc<T> — Atomic Reference Counting (Thread-safe Rc)

**What it is:** Like `Rc<T>`, but thread-safe through atomic operations.

**Key characteristics:**
- Atomic reference counting — safe to share across threads
- Still immutable by default
- Slightly more expensive than `Rc` (atomic operations are slower)
- Can only be used with thread-safe types (`Send + Sync`)

**When to use:**
Always use `Arc` instead of `Rc` when sharing data across threads.

---

### 2.6 Arc<Mutex<T>> — Thread-safe Shared Mutable State

**This is the Rust equivalent of a Python object shared across threads.**

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());  // 10
}
```

**How it works:**
1. `Arc::clone(&counter)` — Each thread gets a reference-counted pointer to the same data
2. `counter.lock()` — Acquires the lock, returning a mutable reference
3. `*num += 1` — Mutates the protected data
4. Lock is released when the guard goes out of scope
5. When the last `Arc` is dropped, the data is freed

**Performance considerations:**
- Lock contention matters — if many threads need the lock, they'll block each other
- For simple operations, the lock overhead is significant
- Consider channel-based architectures for throughput-heavy workloads

---

### 2.7 Send and Sync Traits (Brief Overview)

**Send:** A type is `Send` if it can be transferred safely between threads.

- Most types are `Send`: `i32`, `String`, `Vec<T>` (if `T` is Send)
- Not `Send`: `Rc<T>` (uses non-atomic reference counting)
- If you implement `Send` wrong, you get a compiler error

**Sync:** A type is `Sync` if `&T` can be shared safely between threads.

- Most types are `Sync`: `i32`, `Mutex<T>`, `Arc<T>`
- Not `Sync`: `Cell<T>`, `RefCell<T>` (use non-atomic runtime borrow checking)

**In practice:** You rarely implement these manually. The compiler derives them for you. They're mostly constraints that prevent you from doing something unsafe:

```rust
// ❌ ERROR: Rc is not Send
let rc = Rc::new(5);
thread::spawn(move || {
    println!("{}", rc);
});

// ✅ OK: Arc is Send
let arc = Arc::new(5);
thread::spawn(move || {
    println!("{}", arc);
});
```

---

### 2.8 Channels vs Shared State

**Use channels when:**
- You have a producer-consumer pattern
- You want to decouple threads
- You're distributing work
- You want to avoid deadlocks

**Use shared state when:**
- You need low-latency access to shared data
- Multiple threads need to query/update the same state
- The overhead of channel communication is too high
- You're building a shared cache or state machine

**Best practice:** Start with channels. Only use shared state if profiling shows you need it.

---

## Summary Table

| Feature | Thread-safe? | Mutable? | Shared? | Use case |
|---------|-------------|----------|---------|----------|
| `Box<T>` | N/A | Yes | No | Recursive types, trait objects |
| `Rc<T>` | No | No | Yes | Shared immutable single-threaded |
| `RefCell<T>` | No | Yes (interior mut) | No | Runtime borrow checking |
| `Rc<RefCell<T>>` | No | Yes | Yes | Shared mutable single-threaded |
| `Arc<T>` | Yes | No | Yes | Shared immutable multi-threaded |
| `Arc<Mutex<T>>` | Yes | Yes (with lock) | Yes | **Shared mutable multi-threaded** |
| Channel | Yes | N/A | N/A | Message passing |

---

## Key Takeaways

1. **Smart pointers solve real problems:** Recursive types, shared ownership, interior mutability
2. **Fearless concurrency:** Rust's compiler prevents data races at compile time
3. **Python connection:** `Arc<Mutex<T>>` ≈ Python objects (reference counted, mutable by default)
4. **Trade-offs:**
   - Rust requires you to think about ownership and threading
   - Python is automatic but slower and less flexible
5. **Choose the right tool:**
   - Simple ownership? Regular variables
   - Shared immutable? `Rc<T>` or `Arc<T>`
   - Shared mutable single-threaded? `Rc<RefCell<T>>`
   - Shared mutable multi-threaded? `Arc<Mutex<T>>`
   - Decoupled threads? Channels
