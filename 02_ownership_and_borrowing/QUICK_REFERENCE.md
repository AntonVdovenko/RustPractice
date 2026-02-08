# Ownership & Borrowing - Quick Reference Card

Print this out or keep it handy while coding!

---

## The Three Rules

```
1. Each value has ONE owner (at a time)
2. When owner goes out of scope, value is DROPPED
3. Ownership CAN be transferred (MOVED)
```

---

## Move vs Copy

| Type | Assignment | Valid After | Example |
|------|-----------|-------------|---------|
| **Copy** (stack) | Copies | Both valid | `let y = x;` where x: i32 |
| **Move** (heap) | Transfers | Only new | `let s2 = s1;` where s1: String |

**Copy types:** i32, f64, bool, char, arrays of Copy, tuples of Copy

**Non-Copy types:** String, Vec, HashMap, and most custom types

---

## Borrowing Rules

| Situation | Rule | Example |
|-----------|------|---------|
| **Multiple immutable** | ✅ OK | `let r1 = &s; let r2 = &s;` |
| **One mutable** | ✅ OK | `let r = &mut s;` |
| **Both at once** | ❌ ERROR | `let r = &s; let m = &mut s;` |

**Remember:** Borrows end when last USED, not at scope end!

```rust
let s = String::from("hello");
let r = &s;
println!("{}", r);  // r last used here, borrow ends

let m = &mut s;  // ✅ OK now! r is done
```

---

## Reference Types

| Syntax | Name | Allows | Multiple? |
|--------|------|--------|-----------|
| `&T` | Immutable ref | Read only | ✅ Yes |
| `&mut T` | Mutable ref | Read + write | ❌ No (1 at a time) |
| `T` | Ownership | Full control | ❌ No (1 owner) |

---

## String Cheat Sheet

| Type | Owns? | Where? | Example |
|------|-------|--------|---------|
| `String` | ✅ YES | Heap | `String::from("hello")` |
| `&String` | ❌ NO | Borrows | `&s` |
| `&str` | ❌ NO | Borrows | `&s[..]` or `"literal"` |

**In function signatures:** Use `&str`, not `&String`!
```rust
fn process(s: &str)  // ✅ Good: works with String, &str, slices, literals
fn process(s: &String)  // ❌ Bad: only works with &String
fn process(s: String)  // ❌ Bad: takes ownership, can't reuse
```

**Conversions:**
```rust
// String → &str (free)
let s = String::from("hello");
let r: &str = &s;  // Automatic coercion

// &str → String (allocates)
let r = "hello";
let s = r.to_string();  // Allocates
```

---

## Slice Cheat Sheet

| Type | Use Case | Example |
|------|----------|---------|
| `&str` | String slice | `&s[0..5]` or `&s[..]` |
| `&[T]` | Array/Vec slice | `&v[1..3]` or `&v[..]` |
| `&mut [T]` | Mutable slice | `&mut v[..]` |

**In function signatures:** Use slices, not collections!
```rust
fn sum(nums: &[i32]) -> i32 { nums.iter().sum() }
// Works with:
sum(&vec![1,2,3]);      // Vector
sum(&[1,2,3]);          // Array literal
sum(&v[1..3]);          // Slice of vector
```

---

## Methods: self, &self, &mut self

| Method signature | Type | Use case |
|------------------|------|----------|
| `fn foo(self)` | Takes ownership | Consumes, transforms, returns new |
| `fn foo(&self)` | Immutable borrow | Reads data, doesn't modify |
| `fn foo(&mut self)` | Mutable borrow | Modifies struct in place |

```rust
impl User {
    fn new(name: String) -> User { ... }  // Creates, takes ownership of name
    fn display(&self) { ... }  // Just reads
    fn update_email(&mut self, email: String) { ... }  // Modifies
    fn into_uppercase(self) -> User { ... }  // Consumes self
}
```

---

## Common Error: Use After Move

```rust
❌ WRONG:
let s1 = String::from("hello");
let s2 = s1;  // Move
println!("{}", s1);  // ERROR: s1 is invalid

✅ RIGHT (Move):
let s1 = String::from("hello");
let s2 = s1;  // Move
println!("{}", s2);  // OK

✅ RIGHT (Borrow):
let s1 = String::from("hello");
let s2 = &s1;  // Borrow
println!("{}", s1);  // OK
println!("{}", s2);  // OK
```

---

## Common Error: Multiple Mutable Borrows

```rust
❌ WRONG:
let mut s = String::from("hello");
let r1 = &mut s;
let r2 = &mut s;  // ERROR: can't borrow twice mutably

✅ RIGHT:
let mut s = String::from("hello");
let r1 = &mut s;
r1.push_str(" world");  // Use r1
let r2 = &mut s;  // OK: r1 is done
r2.push_str("!");
```

---

## Common Error: Mixing Borrows

```rust
❌ WRONG:
let mut s = String::from("hello");
let r = &s;  // Immutable borrow
let m = &mut s;  // ERROR: can't have mutable with immutable
println!("{}", r);

✅ RIGHT:
let mut s = String::from("hello");
let r = &s;
println!("{}", r);  // r last used here, borrow ends
let m = &mut s;  // OK: r is done
m.push_str(" world");
```

---

## Ownership Decision Tree

```
START: Do I have a value?
│
├─→ Do I need to OWN it? (create, store, modify long-term)
│   ├─→ YES: Use `let x = value` (move or copy)
│   └─→ NO:  Use `let x = &value` (borrow)
│
└─→ Do I need to MODIFY it?
    ├─→ YES: Use `&mut value` (mutable borrow)
    └─→ NO:  Use `&value` (immutable borrow)
```

---

## Stack vs Heap

| | Stack | Heap |
|---|-------|------|
| **Size** | Must know at compile time | Unknown at compile time |
| **Speed** | Very fast | Slower |
| **Management** | Automatic, LIFO | Manual (ownership) |
| **Examples** | i32, bool, [T; N] | String, Vec, HashMap |

**Why it matters:** Heap types are MOVED (not copied) because copies would be expensive

---

## Copy Trait

Types with Copy trait are **automatically duplicated** on assignment:

```rust
// i32 is Copy
let x = 5;
let y = x;
// Both x and y are valid (bits were copied)

// String is NOT Copy
let s1 = String::from("hello");
let s2 = s1;
// s1 is now invalid (ownership moved)
```

**Why?** Copy types are small and fast to duplicate. Non-Copy types (heap) would be expensive.

---

## Think Like a Rust Programmer

Before writing code, ask:

1. **Who should own this?** (Whose responsibility is cleanup?)
2. **Do I need to modify it?** (&T or &mut T?)
3. **Is the borrow active here?** (Will the compiler allow it?)
4. **Could this outlive the data?** (Avoid dangling refs)

---

## The Golden Rules

1. **Borrow by default** — Only take ownership when necessary
2. **Use &str not &String** — More flexible
3. **Use &[T] not &Vec<T>** — More flexible
4. **Use &T when reading** — Return to caller
5. **Use &mut T when writing** — Modify in place
6. **Use T when transforming** — Return new value

---

## Compiler Error Decoding

| Error | Cause | Fix |
|-------|-------|-----|
| "value borrowed after move" | Used moved value | Borrow instead |
| "cannot borrow as mutable more than once" | Two &mut at once | Use one at a time |
| "cannot borrow as mutable when immutably borrowed" | Mixing &T and &mut T | Wait for &T to end |
| "cannot find value in this scope" | Variable moved or out of scope | Check ownership |
| "missing lifetime specifier" | Function returns reference | Add lifetimes (Module 03) |

---

## Escape Hatches (Use Rarely!)

When borrowing rules seem too restrictive:

| Situation | Solution | Notes |
|-----------|----------|-------|
| Need multiple copies | `.clone()` | Expensive, allocates |
| Need multiple owners | `Rc<T>` | Reference counting (Module 04) |
| Need interior mutability | `RefCell<T>` | Runtime borrow checking (Module 04) |
| Shared mutable state | `Arc<Mutex<T>>` | Thread-safe (Module 05) |

**Don't use these yet!** Master borrowing first.

---

## Practice Mantras

Repeat these until they feel natural:

- **"Rust asks me to think carefully about ownership, preventing bugs."**
- **"Borrowing is free, moving is efficient, cloning is expensive."**
- **"The compiler is helping, not hurting me."**
- **"Borrow by default, own when necessary."**
- **"References are borrowed, not owned."**
- **"&str is better than &String."**
- **"&[T] is better than &Vec<T>."**

---

## One More Time: The Rules

```rust
// Rule 1: One owner
let owner = String::from("data");

// Rule 2: When owner gone, data dropped
{
    let temp = String::from("temp");
}  // dropped here

// Rule 3: Ownership can move
let new_owner = owner;
// old owner (owner) is now invalid

// Borrowing rule 1: Multiple immutable
let r1 = &s;
let r2 = &s;  // ✅ OK

// Borrowing rule 2: One mutable OR many immutable
let r = &s;
// let m = &mut s;  // ❌ ERROR if r still active

// References
&T       // Can read, no modify
&mut T   // Can read and modify
```

---

**Remember:** Every error is the compiler saving you from a bug!
