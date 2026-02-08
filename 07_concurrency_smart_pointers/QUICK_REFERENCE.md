# Quick Reference: Smart Pointers & Concurrency

## Smart Pointers at a Glance

### Box<T> — Heap Allocation
```rust
// Recursive type (linked list node)
enum List<T> {
    Cons(T, Box<List<T>>),  // ✓ Fixed size pointer
    Nil,
}

// Trait object (dynamic dispatch)
let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Circle { radius: 2.0 }),
    Box::new(Rectangle { width: 3.0, height: 4.0 }),
];
```

### Rc<T> — Reference Counting (Single-threaded)
```rust
use std::rc::Rc;

let data = Rc::new(5);
let data_clone = Rc::clone(&data);  // Increment ref count

println!("{}", Rc::strong_count(&data));  // Check ref count
```
**When to use:** Shared immutable data in single-threaded code
**Not thread-safe:** Use Arc instead for threads

### RefCell<T> — Interior Mutability
```rust
use std::cell::RefCell;

let data = RefCell::new(5);
*data.borrow_mut() = 10;  // Mutable access through immutable ref
println!("{}", *data.borrow());  // Immutable access
```
**When to use:** You need mutability through an immutable reference
**Borrow checking:** Runtime (panics if violated), not compile-time

### Rc<RefCell<T>> — Shared Mutable State (Single-threaded)
```rust
use std::rc::Rc;
use std::cell::RefCell;

type NodePtr = Rc<RefCell<Node>>;

let node1: NodePtr = Rc::new(RefCell::new(Node { /* ... */ }));
let node2 = Rc::clone(&node1);  // Shared reference

node1.borrow_mut().neighbors.push(node2);  // Mutate through shared ref
```
**When to use:** Building graphs/trees with shared mutable state
**Equivalent to:** Python objects (reference counted, mutable by default)

## Concurrency Patterns

### Threads
```rust
use std::thread;

let handle = thread::spawn(move || {
    println!("Thread working");
    42  // Return value
});

let result = handle.join().unwrap();  // Block until done
```
**move keyword:** Closure takes ownership (required for threads)
**JoinHandle:** Blocks until thread finishes, returns value

### Channels (Message Passing)
```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();  // transmitter, receiver

thread::spawn(move || {
    tx.send("hello").unwrap();
});

let msg = rx.recv().unwrap();  // Block until message arrives
```
**mpsc:** Multi-Producer, Single-Consumer
**Drop transmitter:** Receiver knows when all senders are gone

### Mutex<T> (Shared State)
```rust
use std::sync::Mutex;

let data = Mutex::new(5);
{
    let mut guard = data.lock().unwrap();  // Acquire lock
    *guard += 1;
}  // Lock released here (guard dropped)

println!("{}", *data.lock().unwrap());
```
**lock():** Blocks if held by another thread
**Guard:** Lock automatically released when dropped
**Unlock pattern:** Hold locks as briefly as possible

### Arc<Mutex<T>> (Thread-safe Shared State)
```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    thread::spawn(move || {
        *counter.lock().unwrap() += 1;
    });
}
```
**Arc:** Atomic Reference Counting (thread-safe Rc)
**Combined:** Arc for sharing + Mutex for synchronization

### RwLock<T> (Read-Write Lock)
```rust
use std::sync::RwLock;

let data = RwLock::new(vec![]);

// Multiple readers allowed
let read1 = data.read().unwrap();
let read2 = data.read().unwrap();  // ✓ Allowed

// Single writer
let write = data.write().unwrap();  // ✗ Would block if readers active
```
**When to use:** Many readers, few writers
**Better than Mutex:** For read-heavy workloads

## Decision Matrix

### Which Smart Pointer?

```
Do you need shared ownership?
├─ No → Use regular variables or Box<T>
│
└─ Yes
   ├─ Single-threaded?
   │  ├─ Immutable? → Rc<T>
   │  └─ Mutable? → Rc<RefCell<T>>
   │
   └─ Multi-threaded?
      ├─ Immutable? → Arc<T>
      └─ Mutable? → Arc<Mutex<T>>
```

### Channels vs Shared State?

```
Do you need to pass work between threads?
├─ Yes → Channels (producer-consumer, pipelines)
│
└─ No, need shared state
   ├─ Simple counters/flags → Arc<Mutex<T>>
   └─ Complex state machine → Consider channels + state machine
```

## Common Patterns

### Pattern: Parallel Map
```rust
let data = vec![1, 2, 3, 4, 5];
let mut handles = vec![];

for value in data {
    let handle = thread::spawn(move || expensive_fn(value));
    handles.push(handle);
}

let results: Vec<_> = handles.into_iter()
    .map(|h| h.join().unwrap())
    .collect();
```

### Pattern: Thread Pool
```rust
let (tx, rx) = mpsc::channel();

for _ in 0..num_workers {
    let rx = Arc::new(Mutex::new(rx.clone()));
    thread::spawn(move || {
        while let Ok(task) = rx.lock().unwrap().recv() {
            execute_task(task);
        }
    });
}
```

### Pattern: Work Distribution
```rust
let data = vec![/* large dataset */];
let chunk_size = (data.len() + num_threads - 1) / num_threads;

for chunk in data.chunks(chunk_size) {
    thread::spawn(move || process_chunk(chunk.to_vec()));
}
```

### Pattern: Shared Counter
```rust
let counter = Arc::new(Mutex::new(0));

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    thread::spawn(move || {
        let mut n = counter.lock().unwrap();
        *n += 1;
    });
}
```

## Troubleshooting

### "cannot move out of"
Data doesn't implement Copy and can't be moved multiple times
```rust
// Solution: Clone or use references
let value = Rc::clone(&value);  // Clone smart pointer
```

### "already borrowed mutably"
RefCell borrow check failed at runtime
```rust
// Solution: Release borrow before taking mutable borrow
let x = data.borrow().value;  // Borrow dropped here
let mut y = data.borrow_mut();  // ✓ Now OK
```

### "does not implement Send"
Type can't be transferred to another thread
```rust
// Rc is not Send, Arc is
let data = Arc::new(Rc::new(5));  // ✗ Arc<Rc> not Send
let data = Arc::new(5);  // ✓ OK
```

### "wait, this won't compile... it's unsafe"
Using threads requires Send types
```rust
// Only Send types can cross thread boundaries
thread::spawn(move || {
    println!("{:?}", data);  // data must be Send
});
```

### Program hangs (Deadlock)
Threads waiting for locks held by each other
```rust
// Always acquire locks in same order
// Thread 1: lock(A) then lock(B)
// Thread 2: lock(A) then lock(B)  ✓ Same order
// NOT:      lock(B) then lock(A)  ✗ Different order
```

## Performance Tips

### Minimize Lock Contention
```rust
// ✗ Bad: Hold lock while doing work
let mut guard = counter.lock().unwrap();
do_expensive_work();
*guard += 1;

// ✓ Good: Hold lock only when needed
do_expensive_work();
{
    let mut guard = counter.lock().unwrap();
    *guard += 1;
}
```

### Avoid Lock Cascades
```rust
// ✗ Bad: Holding multiple locks
let a = lock_a.lock().unwrap();
let b = lock_b.lock().unwrap();  // Deadlock risk

// ✓ Good: One lock at a time
{
    let a = lock_a.lock().unwrap();
    // use a
}
{
    let b = lock_b.lock().unwrap();
    // use b
}
```

### Use Channels for Decoupling
```rust
// ✗ Bad: Direct shared state
let counter = Arc::new(Mutex::new(0));
// All threads contend on same lock

// ✓ Better: Local counters + merge
let (tx, rx) = mpsc::channel();
// Each thread uses its own counter, sends result
```

### RwLock for Read-Heavy
```rust
// ✗ For read-heavy: Mutex bottleneck
let data = Arc::new(Mutex::new(HashMap::new()));

// ✓ Better: RwLock allows multiple readers
let data = Arc::new(RwLock::new(HashMap::new()));
```

## Trait Bounds for Concurrency

| Trait | Means | Consequence |
|-------|-------|------------|
| `Send` | Can move to another thread | OK to pass to thread |
| `Sync` | `&T` can be shared between threads | OK in Arc |
| `Send + Sync` | Both conditions met | Fully thread-safe |

Most types auto-implement these. Only types with interior mutability need care:
- `Cell<T>` - not Send, not Sync
- `RefCell<T>` - not Send, not Sync
- `Mutex<T>` - Send if T is Send, Sync if T is Send
- `Arc<T>` - Send if T is Send, Sync if T is Sync

## Cheat Sheet: Which Type?

```
Single-threaded, shared immutable   → Rc<T>
Single-threaded, shared mutable     → Rc<RefCell<T>>
Multi-threaded, shared immutable    → Arc<T>
Multi-threaded, shared mutable      → Arc<Mutex<T>>
Many readers, few writers           → Arc<RwLock<T>>
Message passing between threads     → mpsc::channel
Work distribution to many threads   → Thread pool with channels
Parallel computation over data      → Threads + channels or rayon
```

## For Python ML Engineers

### Equivalent Patterns

**Python: Reference-counted mutable object**
```python
counter = {"value": 0}  # Multiple references, mutable
obj2 = counter          # Same object
obj2["value"] += 1      # Visible through both
```

**Rust: Arc<Mutex<T>>**
```rust
let counter = Arc::new(Mutex::new(0));
let counter2 = Arc::clone(&counter);
*counter2.lock().unwrap() += 1;
```

**Python: Shared state in threads (with lock)**
```python
import threading
lock = threading.Lock()
data = {}

with lock:
    data[key] = value
```

**Rust: Arc<Mutex<T>>**
```rust
let data = Arc::new(Mutex::new(HashMap::new()));
{
    let mut d = data.lock().unwrap();
    d.insert(key, value);
}
```

The main difference: Rust requires you to be explicit about threading concerns. Python hides it (GIL makes it slow but safe).
