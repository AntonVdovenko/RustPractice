# Rust Module 01: Quick Reference Card

## Variables

```rust
let x = 5;              // Immutable, type inferred
let x: i32 = 5;        // Immutable, explicit type
let mut y = 5;         // Mutable
y = 10;                // OK

const PI: f64 = 3.14;  // Constant (compile-time)
```

## Basic Types

```rust
// Integers
let a: i8 = 127;       // -128 to 127
let b: u8 = 255;       // 0 to 255
let c: i32 = 42;       // Default for integer literals
let d: i64 = 9223372036854775807;
let e: isize = 10;     // Platform-dependent

// Floats
let f: f32 = 2.5;      // Single precision
let g: f64 = 3.14;     // Default for float literals

// Booleans
let t: bool = true;
let f: bool = false;

// Characters
let ch: char = 'a';
let emoji: char = '😀';

// Strings
let s: &str = "hello";           // String slice (immutable)
let msg: String = String::from("world");  // Owned string (mutable)
let msg2 = "text".to_string();   // Convert &str to String
```

## Functions

```rust
fn simple() {
    println!("No parameters, no return");
}

fn with_params(x: i32, y: i32) -> i32 {
    x + y  // Implicit return (no semicolon)
}

fn explicit_return(x: i32) -> i32 {
    return x * 2;  // Explicit return (rare)
}

fn returns_string(name: &str) -> String {
    format!("Hello, {}", name)
}

fn returns_nothing(x: i32) {
    println!("{}", x);  // No return type = returns ()
}
```

## Control Flow

### if/else (Expressions)

```rust
// As statement
if x > 0 {
    println!("Positive");
} else if x < 0 {
    println!("Negative");
} else {
    println!("Zero");
}

// As expression
let result = if x > 0 { "pos" } else { "non-pos" };
```

### Loops

```rust
// Infinite loop
loop {
    if counter == 5 { break; }
    counter += 1;
}

// while loop
while x > 0 {
    println!("{}", x);
    x -= 1;
}

// for loop with range
for i in 0..5 {      // 0, 1, 2, 3, 4 (excludes 5)
    println!("{}", i);
}

for i in 0..=5 {     // 0, 1, 2, 3, 4, 5 (includes 5)
    println!("{}", i);
}

// for loop over collection
let arr = [1, 2, 3];
for item in &arr {
    println!("{}", item);
}
```

### match (Pattern Matching)

```rust
match number {
    1 => println!("One"),
    2 => println!("Two"),
    3 | 4 => println!("Three or Four"),
    5..=10 => println!("Five to Ten"),
    _ => println!("Other"),
}
```

## Strings

```rust
// &str — String slice
let s: &str = "hello";              // String literal
let empty: &str = "";
let multi: &str = "Line 1\nLine 2";

// String — Owned string
let mut msg = String::new();
msg.push_str("Hello");
msg.push(' ');
msg.push('w');
println!("{}", msg);  // "Hello w"

// Conversions
let s1 = "text".to_string();             // &str -> String
let s2 = String::from("text");           // &str -> String
let s3: String = format!("Value: {}", 5);  // Format with values
```

## Collections

```rust
// Fixed-size arrays
let arr: [i32; 3] = [1, 2, 3];
let arr = [0; 5];  // [0, 0, 0, 0, 0]
println!("{}", arr[0]);  // Indexing

// Vectors (dynamic)
let mut vec = vec![1, 2, 3];
vec.push(4);           // Add element
vec.pop();             // Remove last
println!("{}", vec.len());  // Get length
for item in &vec {
    println!("{}", item);
}
```

## Type Casting & Conversions

```rust
// Cast with as
let x: i32 = 10;
let y: f64 = x as f64;  // i32 -> f64

let z: f64 = 3.99;
let w: i32 = z as i32;  // f64 -> i32 (truncates to 3)

// Parse string to number
let num_str = "42";
let num: i32 = num_str.parse().unwrap();

let num: i32 = num_str.parse().unwrap_or(0);  // Default to 0 if parse fails

// Convert number to string
let s = format!("{}", 42);
let s = 42.to_string();
```

## Macros (with !)

```rust
println!("Hello, {}", name);      // Print with newline
print!("No newline");              // Print without newline
format!("Result: {}", x)           // Create formatted string
vec![1, 2, 3]                      // Create vector
panic!("Error message")            // Crash with message
```

## Operators

```rust
// Arithmetic
x + y  // Addition
x - y  // Subtraction
x * y  // Multiplication
x / y  // Division (integer if both ints)
x % y  // Modulo

// Comparison
x == y  // Equal
x != y  // Not equal
x < y   // Less than
x > y   // Greater than
x <= y  // Less or equal
x >= y  // Greater or equal

// Logical
x && y  // AND
x || y  // OR
!x      // NOT

// Assignment
x = 5          // Assign
x += 1         // Add and assign
x -= 1         // Subtract and assign
x *= 2         // Multiply and assign
x /= 2         // Divide and assign
```

## Comments

```rust
// Single-line comment

/* Multi-line
   comment */

/// Documentation comment (on items)
/// Use markdown here
fn add(a: i32, b: i32) -> i32 {
    a + b
}

//! Module-level documentation
//! Documents the enclosing module
```

## Common Patterns

### Check if even/odd
```rust
if n % 2 == 0 { "even" } else { "odd" }
```

### Maximum of two values
```rust
if a > b { a } else { b }
```

### Check divisibility
```rust
if n % 3 == 0 { "divisible by 3" }
```

### Convert and handle error
```rust
match num_str.parse::<i32>() {
    Ok(num) => println!("{}", num),
    Err(_) => println!("Invalid number"),
}
```

### Range iteration
```rust
for i in 1..=10 {  // 1 to 10 inclusive
    println!("{}", i);
}
```

## Python ↔ Rust at a Glance

| Concept | Python | Rust |
|---------|--------|------|
| Variable | `x = 5` | `let x = 5;` |
| Mutable variable | `x = 10` (no syntax) | `let mut x = 5; x = 10;` |
| Function | `def add(a, b):` | `fn add(a: i32, b: i32) -> i32 {` |
| Return value | `return a + b` | `a + b` (or `return a + b;`) |
| String | `"text"` | `"text"` (type: `&str`) |
| List | `[1, 2, 3]` | `vec![1, 2, 3]` |
| Print | `print("text")` | `println!("text");` |
| Loop | `while x > 0:` | `while x > 0 {` |
| For loop | `for i in range(5):` | `for i in 0..5 {` |
| If expression | `x if cond else y` | `if cond { x } else { y }` |
| Comments | `# comment` | `// comment` |

## Debugging

### Print Debug Info
```rust
println!("x = {:?}", vec);  // Prints [1, 2, 3]
dbg!(x);                     // Prints file, line, and value
```

### Understanding Compiler Errors

```
error[E0308]: mismatched types
  --> file.rs:5:17
   |
5  | let x: i32 = "5";
   |        ---   ^^^ expected `i32`, found `&str`
```

**Read it as:** At line 5, character 17, you said the type is i32 but gave it a &str.

## Module 01 Checklist

- [ ] Understand `let` vs `let mut` vs `const`
- [ ] Know the basic types (i32, f64, bool, char, &str, String)
- [ ] Write functions with parameters and return types
- [ ] Use if/else expressions to compute values
- [ ] Create loops with for, while, and loop
- [ ] Use ranges (0..5, 0..=5)
- [ ] Understand semicolons matter for return values
- [ ] Distinguish &str (slice) from String (owned)
- [ ] Cast types with `as`
- [ ] Read and understand compiler errors

## Next Steps

After mastering Module 01:

1. Practice ownership in Module 02
2. Learn about references and borrowing
3. Understand Rust's memory safety system
4. Build more complex programs with structs

Good luck! 🦀
