# Module 02: Ownership and Borrowing

## The Foundation: Why Ownership Matters

As a Python ML Engineer, you're accustomed to Python's garbage collector automatically managing memory. Rust takes a radically different approach: **ownership**. The compiler tracks WHO owns each piece of data and automatically frees it when the owner goes out of scope. No garbage collector. No manual memory management. **Ownership is the fundamental concept that makes Rust safe and fast.**

This module is critical because:
1. Ownership is **the biggest mental shift** from Python
2. It's the reason Rust can guarantee memory safety without a GC
3. Understanding it will make everything else in Rust click into place

---

## Part 1: The Stack vs The Heap

### Why This Matters in Rust (But Not Python)

In Python, you never think about stack vs heap. The language abstracts it away. Rust exposes this distinction because it directly impacts ownership and memory management.

**The Stack:**
- Fast, organized memory where data is stored in LIFO (Last-In-First-Out) order
- Size must be known at compile time
- Used for fixed-size types: integers, floats, booleans, etc.
- Automatically cleaned up when a variable goes out of scope
- Examples: `i32`, `f64`, `bool`, `char`, tuples of fixed-size types

**The Heap:**
- Slower, dynamic memory for data with size unknown at compile time
- Can grow and shrink at runtime
- Requires a pointer on the stack to access heap memory
- NOT automatically cleaned up when a pointer goes out of scope (without ownership rules)
- Examples: `String`, `Vec<T>`, `HashMap`, any dynamically-sized data

### Visual Example

```rust
// Stack allocation - size known at compile time
let x: i32 = 5;        // i32 is 4 bytes, stored directly on stack

// Heap allocation - size unknown at compile time
let s = String::from("hello");  // String data on heap, pointer on stack
```

Memory layout:
```
Stack:                     Heap:
┌─────────────┐           ┌───┬───┬───┬───┬───┐
│ x: 5        │           │ h │ e │ l │ l │ o │
└─────────────┘           └───┴───┴───┴───┴───┘
                           ▲
┌─────────────┐           │
│ s.ptr  ────────────────┘
│ s.len   5
│ s.cap   5
└─────────────┘
```

### Difference from Python

**Python:**
```python
s = [1, 2, 3]
t = s
# Both s and t point to the SAME list object
# The list is never freed because the GC tracks all references
```

**Rust:**
```rust
let s = vec![1, 2, 3];  // Vec allocated on heap
let t = s;              // Ownership MOVES to t, s is now INVALID
// s is no longer accessible
// When t goes out of scope, the vec is freed
```

This fundamental difference is what makes ownership necessary.

---

## Part 2: The Three Ownership Rules

Rust has three ironclad rules for ownership:

### Rule 1: Each Value Has One Owner
```rust
let s1 = String::from("hello");
// s1 is the owner of the String data
```

### Rule 2: When Owner Goes Out of Scope, Value Is Dropped
```rust
{
    let s = String::from("hello");
    // s owns a String on the heap
} // s goes out of scope here
  // The String is automatically freed (dropped)
  // No memory leak, no garbage collector needed
```

### Rule 3: Ownership Can Transfer (Move), But There Can Only Be One Owner
```rust
let s1 = String::from("hello");
let s2 = s1;  // Ownership MOVES from s1 to s2
              // s1 is now INVALID (dropped)
              // Trying to use s1 here causes a compile error

println!("{}", s1);  // ERROR: value borrowed after move
println!("{}", s2);  // OK: s2 owns the String
```

---

## Part 3: Move Semantics

### The Move: Rust's Answer to "What Happens on Assignment?"

**In Python:**
```python
a = [1, 2, 3]
b = a
# Both variables reference the SAME list
# Reference count incremented
# If you modify b, a sees the change
a.append(4)
print(b)  # [1, 2, 3, 4] - same list!
```

**In Rust:**
```rust
let a = vec![1, 2, 3];
let b = a;  // Ownership MOVES to b
            // a becomes INVALID
            // No deep copy happens
            // No reference counting

// a[0];  // ERROR: borrow of moved value
println!("{:?}", b);  // OK: [1, 2, 3]
```

### Why Move Semantics?

This seems harsh compared to Python, but it's **brilliant** because:
1. **No reference counting overhead** — Rust doesn't need to track reference counts
2. **Clear ownership** — At any moment, you know exactly who owns the data
3. **Deterministic cleanup** — When the owner goes out of scope, cleanup happens immediately, not when GC runs
4. **No garbage collector pauses** — You get real-time guarantees

### Key Insight: Move vs Copy

Not all assignments are moves. Stack-allocated types are **copied**:

```rust
let x = 5;      // i32 on stack
let y = x;      // x is COPIED to y
println!("{}", x);  // OK! x is still valid (it was copied, not moved)
```

This works because:
- `i32` is `Copy` trait
- It's small and efficient to copy the bits
- No heap allocation to manage

**Stack types that are `Copy`:**
- All numeric types: `i32`, `f64`, etc.
- `bool`, `char`
- Tuples of `Copy` types: `(i32, bool)`

**Heap types are NOT `Copy`:**
- `String` — moved, not copied
- `Vec<T>` — moved, not copied
- `HashMap<K, V>` — moved, not copied

---

## Part 4: Clone vs Copy

### Copy (Implicit, Cheap)
```rust
let x = 5;
let y = x;
// x is COPIED (because i32 is Copy)
// Both x and y are valid and independent
// The bits are just duplicated — very fast
```

### Clone (Explicit, Expensive)
```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // Explicit deep copy of the String
                      // Allocates new heap memory
                      // Copies the contents
// Both s1 and s2 are valid
// s1 and s2 own SEPARATE String data
```

### When to Clone

Clone is expensive (allocates memory), so use it sparingly:

```rust
let original = String::from("data");

// Option 1: Move (most efficient)
let owned = original;  // original becomes invalid, no allocation
// Can't use original anymore

// Option 2: Borrow (no copy, no move)
let borrowed = &original;  // Just borrow a reference
// original is still valid, can still use it
println!("{}", original);  // OK!

// Option 3: Clone (expensive, only when needed)
let copy = original.clone();  // Allocate new String
// Both original and copy are valid
// Use only when you need TWO independent copies
```

---

## Part 5: References and Borrowing

### What is a Reference?

A reference is a **pointer to data you don't own**. It lets you ACCESS data without TRANSFERRING ownership.

### Immutable References: `&T`

```rust
let s = String::from("hello");
let r = &s;  // Borrow s as immutable reference
             // r can READ the data
             // r CANNOT MODIFY the data
             // s is still the owner

println!("{}", s);  // OK! s still owns the String
println!("{}", r);  // OK! r can read it
```

### Mutable References: `&mut T`

```rust
let mut s = String::from("hello");
let r = &mut s;  // Borrow s as MUTABLE reference
                 // r can READ and MODIFY the data
                 // s is still the owner

r.push_str(" world");
println!("{}", s);  // OK! "hello world"
```

### The Crucial Difference from Python

**Python:**
```python
def append_world(s):
    s.append("world")

my_list = ["hello"]
append_world(my_list)
# my_list is modified in place
# No special syntax needed
```

**Rust:**
```rust
fn append_world(s: &mut String) {  // Mutable reference
    s.push_str(" world");
}

let mut s = String::from("hello");
append_world(&mut s);  // Pass mutable reference
// s is still the owner, modified in place
println!("{}", s);  // "hello world"
```

The difference: **Rust forces you to explicitly mark mutability**. This clarity is powerful — you see at call sites exactly which functions will modify data.

---

## Part 6: The Borrowing Rules

These rules are **checked at compile time** and are absolute:

### Rule 1: Multiple Immutable References OR One Mutable Reference
```rust
let s = String::from("hello");

// Multiple immutable references - OK
let r1 = &s;
let r2 = &s;
let r3 = &s;
println!("{}, {}, {}", r1, r2, r3);  // All valid

// Cannot have mutable reference alongside immutable references
let r = &s;
let m = &mut s;  // ERROR: cannot have mutable reference with immutable ones
```

### Rule 2: No Overlapping Mutable References
```rust
let mut s = String::from("hello");

let m1 = &mut s;
let m2 = &mut s;  // ERROR: cannot borrow s as mutable twice

m1.push_str(" world");
println!("{}", m1);
```

**Why?** Because if two mutable references existed, they could modify the same data simultaneously, violating Rust's safety guarantees.

### Rule 3: References Must Be Valid

A reference is valid if:
1. It was created from a valid owner
2. The owner hasn't moved
3. The owner hasn't been dropped
4. The owner lives long enough (lifetimes)

---

## Part 7: Dangling References

### What is a Dangling Reference?

A dangling reference points to data that has been freed.

**Python doesn't have this problem:**
```python
def create_string():
    s = "hello"
    return s  # Reference to string is returned

r = create_string()
print(r)  # Works! Python's GC keeps the string alive
```

**Rust prevents this at compile time:**
```rust
fn create_string() -> &String {
    let s = String::from("hello");
    &s  // ERROR: cannot return reference to local variable
        // s is dropped when function returns
        // returning a reference to dropped data is invalid
}
```

**The solution: Return ownership**
```rust
fn create_string() -> String {  // Return the String itself
    let s = String::from("hello");
    s  // Move ownership to caller
}

let s = create_string();  // s now owns the String
println!("{}", s);  // OK!
```

**Dangling reference prevention is Rust's killer feature.** The compiler guarantees you'll never have use-after-free bugs.

---

## Part 8: Slices

### What is a Slice?

A slice is a **reference to a contiguous sequence** of elements in a collection. It doesn't own the data; it borrows it.

### String Slices: `&str`

```rust
let s = String::from("hello world");

let hello = &s[0..5];      // Reference to bytes 0-4: "hello"
let world = &s[6..11];     // Reference to bytes 6-10: "world"

// Shorthand
let hello = &s[..5];       // Start from beginning
let world = &s[6..];       // End to string's end
let all = &s[..];          // Entire string
```

**Key insight: `&str` is what you often use in function signatures**

```rust
// Bad: takes ownership
fn get_first_word(s: String) -> String {
    // ...
}

// Good: borrows the string
fn get_first_word(s: &str) -> &str {
    // Works with &String, &str, and string literals
    // More flexible and doesn't require ownership transfer
}
```

### Array/Vector Slices: `&[T]`

```rust
let numbers = vec![1, 2, 3, 4, 5];

let slice1 = &numbers[0..3];    // [1, 2, 3]
let slice2 = &numbers[2..];     // [3, 4, 5]

fn sum_slice(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

println!("{}", sum_slice(&numbers));     // Pass vector as slice
println!("{}", sum_slice(&[1, 2, 3]));   // Pass array as slice
```

### Why Slices Matter

**Python:**
```python
def process_list(items):
    for item in items:
        print(item)

my_list = [1, 2, 3, 4, 5]
process_list(my_list)
process_list([1, 2, 3])  # Any iterable works
```

**Rust without slices:**
```rust
fn process_list(items: Vec<i32>) {  // Takes ownership
    for item in items {
        println!("{}", item);
    }
}

let my_vec = vec![1, 2, 3, 4, 5];
process_list(my_vec);  // my_vec is moved, invalid after
process_list(vec![1, 2, 3]);  // Have to create new vector each time
```

**Rust with slices:**
```rust
fn process_list(items: &[i32]) {  // Borrows a slice
    for item in items {
        println!("{}", item);
    }
}

let my_vec = vec![1, 2, 3, 4, 5];
process_list(&my_vec);     // my_vec still valid
process_list(&[1, 2, 3]);  // Works with array literal
process_list(&my_vec[1..3]);  // Works with slice
```

Slices are flexible and don't require ownership transfer.

---

## Part 9: String Deep Dive

### String vs &str: The Confusion Point

This is the #1 source of confusion for Rust learners. Let me be crystal clear:

| Property | `String` | `&str` |
|----------|----------|--------|
| **Ownership** | Owns the data | Borrows the data |
| **Size** | Dynamic, heap-allocated | Fixed length at runtime |
| **Mutability** | Can be `mut String` | Always immutable (ref) |
| **Creation** | `String::from("hello")` or `"text".to_string()` | String literal or from `&String` |
| **When to use** | When you need to own and modify | When receiving as parameter |

### String Ownership Flow

```rust
// String literals are &str (stored in binary, not heap)
let literal = "hello";           // Type: &'static str

// To own a String, use String::from or .to_string()
let owned = String::from("hello");      // Allocates on heap
let owned2 = "hello".to_string();       // Also allocates on heap

// Borrowing a String gives &str
let owned = String::from("hello");
let borrowed: &str = &owned;     // &String coerces to &str

// Slicing a String gives &str
let owned = String::from("hello world");
let word: &str = &owned[0..5];   // "hello"
```

### Conversions

```rust
// String -> &str (free, borrowing)
let s = String::from("hello");
let r: &str = &s;      // Deref coercion happens automatically
let r: &str = s.as_str();  // Explicit

// &str -> String (allocates memory)
let r = "hello";
let s: String = r.to_string();
let s: String = String::from(r);

// &str -> &String (impossible! But &String -> &str works)
let s = String::from("hello");
let r: &str = &s;  // OK - String derefs to &str
let s: &String = &r;  // ERROR - can't go backward
```

### Common Patterns

```rust
// Function that works with any string
fn process(s: &str) {  // Use &str, not String
    println!("{}", s);
}

// Returning owned String
fn create() -> String {
    String::from("hello")
}

// Returning borrowed string
fn borrow(s: &String) -> &str {
    &s[0..5]
}

// String building
let mut s = String::new();
s.push_str("hello");
s.push(' ');
s.push_str("world");

// String concatenation
let s1 = String::from("hello");
let s2 = String::from("world");
let s3 = s1 + " " + &s2;  // Note: &s2, because + borrows second arg
// After this: s1 is moved, s2 is still valid

// Better concatenation
let s1 = String::from("hello");
let s2 = String::from("world");
let s3 = format!("{} {}", s1, s2);  // s1 and s2 still valid
```

### Python Comparison

**Python strings are always immutable and garbage collected:**
```python
s = "hello"
s = s + " world"  # Creates new string, old one eventually freed by GC
```

**Rust Strings can be mutable but require explicit mut:**
```rust
let mut s = String::from("hello");
s.push_str(" world");  // Modify in place

// String literals are immutable by default
let s = "hello";       // &str
s.push_str(" world");  // ERROR: can't mutate &str
```

---

## Part 10: Mental Models and Thinking in Rust

### The Python ML Engineer's Brain Shift

**Your Python mental model:**
```
everything is an object reference
↓
garbage collector handles cleanup
↓
Just use whatever you need
```

**Rust's mental model:**
```
Does this value need to own the data?
├─ YES: take ownership with `let x = value`
│       value moves, previous owner invalid
│
└─ NO: borrow a reference with `let x = &value`
       you can read (or read+write if &mut)
       original owner still valid
       cleanup happens when owner goes out of scope
```

### Three Questions to Ask

When you write code in Rust, ask:

1. **Who should own this data?**
   - If a function creates data and returns it: return ownership
   - If a function uses data temporarily: borrow a reference

2. **Is this data static-sized (stack) or dynamic (heap)?**
   - Stack (i32, bool, [T; N]): Copy, no ownership drama
   - Heap (String, Vec, HashMap): ownership or borrow

3. **Do I need to modify this data?**
   - Read only: &T (immutable reference)
   - Need to modify: &mut T (mutable reference)
   - Own and control: let mut T

### The Compiler is Your Friend

Unlike Python, Rust won't let you compile unsafe code. This feels restrictive at first, but:

```rust
let s = String::from("hello");
let r = &s;
println!("{}", s);  // ERROR at compile time

// But here's the thing: the error message tells you EXACTLY
// what's wrong and how to fix it. No mysterious runtime crashes.
```

This is profoundly different from Python where `TypeError`, `AttributeError`, and `NameError` are runtime surprises.

---

## Part 11: Common Ownership Patterns

### Pattern 1: Take Ownership When You Need to Own

```rust
fn process_owned(data: String) -> String {
    // We own data, can do whatever we want
    let mut result = data;
    result.push_str(" processed");
    result
}

let my_string = String::from("hello");
let processed = process_owned(my_string);  // Ownership moves
// my_string is now invalid
println!("{}", processed);  // OK
```

### Pattern 2: Borrow When You Just Need to Use

```rust
fn print_info(data: &str) {
    // We borrow data, can only read
    println!("Info: {}", data);
}

let my_string = String::from("hello");
print_info(&my_string);  // Borrow, my_string still valid
print_info(&my_string);  // Can call multiple times
println!("{}", my_string);  // Still valid
```

### Pattern 3: Mutable Borrows for Modification

```rust
fn append_exclamation(data: &mut String) {
    data.push('!');
}

let mut my_string = String::from("hello");
append_exclamation(&mut my_string);  // Mutable borrow
println!("{}", my_string);  // "hello!"
```

### Pattern 4: Return Slices from Owned Data

```rust
fn get_first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

let sentence = String::from("hello world");
let word = get_first_word(&sentence);
println!("{}", word);  // "hello"
// sentence still owned by us, word is a borrowed slice
```

### Pattern 5: Struct with Owned and Borrowed Data

```rust
struct Person {
    name: String,      // Owns the name
    title: &str,       // Borrows the title
}

// This requires lifetimes (next module!)
// Usually you'd make both owned:
struct Person {
    name: String,
    title: String,
}
```

---

## Summary

Ownership is the foundation of Rust's safety. Here's what you need to remember:

1. **Stack types (i32, bool, etc.) are Copy** — assignments make copies, no move
2. **Heap types (String, Vec, etc.) are Move** — assignments transfer ownership
3. **One owner at a time** — you can move ownership or borrow references
4. **Immutable borrow (`&T`)** — read-only access, multiple allowed
5. **Mutable borrow (`&mut T`)** — read and write, only one allowed at a time
6. **Compiler enforces safety** — no dangling references, no use-after-free
7. **Slices are references** — flexible, zero-cost way to reference parts of collections
8. **&str for function parameters** — more flexible than taking String ownership
9. **No garbage collector** — cleanup happens when owner goes out of scope
10. **Think about who owns what** — this will guide most of your Rust code

The compile errors you get will feel frustrating at first. But they're *preventing* bugs that would be runtime panics in Python. Lean into the compiler's feedback — it's teaching you Rust's way of thinking.

---

## Next Steps

Once you're comfortable with ownership, you're ready for:
- Lifetimes (explicit lifetime annotations for references)
- Smart pointers (Box, Rc, RefCell)
- Traits and generics
- Error handling

But ownership is the hardest part. Once this clicks, Rust becomes fun.
