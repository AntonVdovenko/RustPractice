# Module 05: Traits, Generics & Lifetimes

## Table of Contents
1. [Traits](#traits)
2. [Generics](#generics)
3. [Lifetimes](#lifetimes)
4. [Common Patterns](#common-patterns)
5. [Python to Rust Translation Guide](#python-to-rust-translation-guide)

---

## Traits

### What Are Traits?

Traits are Rust's version of **interfaces** or **protocols**. They define a set of methods that a type can implement. Think of them as contracts: if a type implements a trait, it promises to provide all the methods defined in that trait.

**Python Equivalent:**
- `abc.ABC` and `@abstractmethod` (Abstract Base Classes)
- `typing.Protocol` (structural subtyping)
- Duck typing (if it quacks like a duck...)

### Defining and Implementing Traits

```rust
// Define a trait
trait Summarizable {
    fn summarize(&self) -> String;
}

// Implement for a type
struct Article {
    title: String,
    author: String,
    content: String,
}

impl Summarizable for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

// Use the trait
fn main() {
    let article = Article {
        title: "Rust is Great".to_string(),
        author: "Jane".to_string(),
        content: "...".to_string(),
    };
    println!("{}", article.summarize());  // Output: Rust is Great by Jane
}
```

**Python Equivalent:**
```python
from abc import ABC, abstractmethod

class Summarizable(ABC):
    @abstractmethod
    def summarize(self) -> str:
        pass

class Article(Summarizable):
    def __init__(self, title: str, author: str, content: str):
        self.title = title
        self.author = author
        self.content = content

    def summarize(self) -> str:
        return f"{self.title} by {self.author}"
```

### Default Trait Method Implementations

Unlike abstract methods in Python, Rust traits can provide default implementations:

```rust
trait Summarizable {
    fn summarize(&self) -> String {
        String::from("(Read more...)")  // Default implementation
    }
}

struct NewsBreak;

impl Summarizable for NewsBreak {
    // Use the default implementation
}

fn main() {
    let news = NewsBreak;
    println!("{}", news.summarize());  // (Read more...)
}
```

You can also call the default implementation from an overridden one:

```rust
impl Summarizable for Article {
    fn summarize(&self) -> String {
        format!("{} - {}",
            self.title,
            <Self as Summarizable>::summarize(self)  // Call default
        )
    }
}
```

### Traits as Parameters

#### Using `impl Trait` (Static Dispatch)

The **generic** approach — the compiler monomorphizes the code.

```rust
fn print_summary(item: impl Summarizable) {
    println!("{}", item.summarize());
}

// Works with any type implementing Summarizable
fn main() {
    let article = Article { /* ... */ };
    print_summary(article);
}
```

**Advantage:** Zero-cost abstraction, no runtime overhead
**Disadvantage:** Can't mix different types in a single call

#### Using `&dyn Trait` (Dynamic Dispatch)

A trait object. The actual type is determined at runtime.

```rust
fn print_summaries(items: &[&dyn Summarizable]) {
    for item in items {
        println!("{}", item.summarize());
    }
}

fn main() {
    let article = Article { /* ... */ };
    let tweet = Tweet { /* ... */ };

    // Mix different types!
    let summaries: Vec<&dyn Summarizable> = vec![&article, &tweet];
    print_summaries(&summaries);
}
```

**Advantage:** Can store different types that implement the trait
**Disadvantage:** Small runtime cost (vtable lookup)

**Python Equivalent:**
```python
# Python's duck typing is similar to &dyn Trait
def print_summaries(items):
    for item in items:
        print(item.summarize())

# Works with anything that has summarize()
print_summaries([article, tweet, newsletter])
```

### Common Standard Traits

#### `Display` and `Debug`

Control how your type prints:

```rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

// Display is for end users
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Debug is for developers (can derive instead)
impl fmt::Debug for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Point")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);      // Display: (1, 2)
    println!("{:?}", p);    // Debug: Point { x: 1, y: 2 }
}
```

#### `Clone` and `Copy`

```rust
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

// Clone is like Python's copy.copy()
let p1 = Point { x: 1, y: 2 };
let p2 = p1.clone();

// Copy is automatic for small types (no explicit clone needed)
let p3 = p1;  // This copies p1, not moves!
println!("{:?}", p1);  // Still valid!
```

#### `PartialEq`, `Eq`, `PartialOrd`, `Ord`

Comparison traits:

```rust
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

fn main() {
    let v1 = Version { major: 1, minor: 0 };
    let v2 = Version { major: 1, minor: 5 };

    println!("{}", v1 == v2);  // false
    println!("{}", v1 < v2);   // true
}
```

**Key difference:**
- `PartialEq`: Some values may not be comparable (like NaN in floats)
- `Eq`: Everything is comparable (integers, strings, etc.)
- `PartialOrd`: Partial ordering
- `Ord`: Total ordering

#### `From` and `Into`

Conversions:

```rust
struct Millimeters(u32);
struct Meters(u32);

impl From<Millimeters> for Meters {
    fn from(mm: Millimeters) -> Self {
        Meters(mm.0 / 1000)
    }
}

fn main() {
    let mm = Millimeters(5500);
    let m: Meters = mm.into();  // Into is automatic with From
    println!("{}", m.0);  // 5
}
```

#### `Default`

Provides a default value:

```rust
#[derive(Default)]
struct Config {
    timeout: u32,
    retries: u32,
}

fn main() {
    let config = Config::default();
    println!("{}, {}", config.timeout, config.retries);  // 0, 0
}

// Custom implementation
impl Default for Config {
    fn default() -> Self {
        Config {
            timeout: 30,
            retries: 3,
        }
    }
}
```

#### `Iterator`

Essential for looping:

```rust
trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // Many default methods: map, filter, fold, etc.
}

fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<_> = nums
        .iter()
        .map(|x| x * 2)
        .collect();

    println!("{:?}", doubled);  // [2, 4, 6]
}
```

### Deriving Traits with `#[derive()]`

Rust can automatically implement some traits:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1;  // Copy
    println!("{:?}", p1);  // Debug
}
```

**Derivable traits:**
- `Clone`, `Copy`
- `Debug`, `Display` (Display can't be derived)
- `PartialEq`, `Eq`, `PartialOrd`, `Ord`
- `Default`, `Hash`

### Trait Bounds

Limit generic types to those that implement certain traits:

```rust
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}

fn main() {
    print_it(5);           // OK: i32 implements Display
    print_it("hello");     // OK: &str implements Display
    // print_it(vec![1, 2]); // ERROR: Vec doesn't implement Display
}
```

#### Multiple Trait Bounds

```rust
fn combine<T: Clone + Display>(item: T) -> String {
    let cloned = item.clone();
    format!("Original: {}, Cloned: {}", item, cloned)
}
```

#### Where Clauses

For complex bounds, use `where`:

```rust
fn complex_function<T, U>(t: T, u: U)
where
    T: Clone + Display,
    U: Iterator + Default,
{
    // Implementation
}
```

### Supertraits

A trait can depend on another trait:

```rust
trait Named {
    fn name(&self) -> &str;
}

trait Pet: Named {  // Pet requires Named
    fn pet(&self);
}

struct Dog {
    name: String,
}

impl Named for Dog {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Pet for Dog {
    fn pet(&self) {
        println!("{} wags tail", self.name());
    }
}
```

---

## Generics

### What Are Generics?

Generics allow you to write code that works with multiple types **without sacrificing type safety**.

**Python Equivalent:**
```python
from typing import TypeVar, Generic, List

T = TypeVar('T')

def find_largest(items: List[T]) -> T:
    return max(items)

class Container(Generic[T]):
    def __init__(self, item: T):
        self.item = item
```

### Generic Functions

```rust
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];

    for &item in &items[1..] {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("{}", largest(&numbers));  // 100

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("{}", largest(&chars));    // y
}
```

### Generic Structs

```rust
struct Point<T> {
    x: T,
    y: T,
}

// Implementation for any T
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Implementation only for T that implements Display
impl<T: std::fmt::Display> Point<T> {
    fn display(&self) {
        println!("({}, {})", self.x, self.y);
    }
}

fn main() {
    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 1.0, y: 4.0 };

    println!("{}", p1.x());  // 5
}
```

### Generic Enums

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}

enum Option<T> {
    Some(T),
    None,
}

// These are built-in to Rust!
fn main() {
    let result: Result<i32, String> = Ok(42);
    let maybe: Option<&str> = Some("hello");
}
```

### Monomorphization: Zero-Cost Abstraction

Rust performs **monomorphization** at compile time. For every concrete type you use a generic with, the compiler generates a separate copy of the code:

```rust
fn generic_fn<T>(t: T) { }

fn main() {
    generic_fn(5i32);      // Compiler generates: generic_fn_i32
    generic_fn("hello");   // Compiler generates: generic_fn_str
    generic_fn(3.14f64);   // Compiler generates: generic_fn_f64
}
```

**No runtime cost!** The compiler generates specialized code for each type.

**Python equivalent:** Python doesn't do this — it's dynamically typed at runtime.

### Trait Bounds on Generics

```rust
// Only works with types that implement PartialOrd and Copy
fn max<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// Using where clause for clarity
fn max_where<T>(a: T, b: T) -> T
where
    T: PartialOrd + Copy,
{
    if a > b { a } else { b }
}

fn main() {
    println!("{}", max(5, 10));        // 10
    println!("{}", max(3.14, 2.71));   // 3.14
}
```

### Generic Methods with Multiple Types

```rust
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T, U> Pair<T, U> {
    fn new(first: T, second: U) -> Self {
        Pair { first, second }
    }
}

// Only for Pair<T, T>
impl<T: std::fmt::Display + PartialOrd> Pair<T, T> {
    fn cmp_display(&self) {
        if self.first >= self.second {
            println!("largest: {}", self.first);
        } else {
            println!("largest: {}", self.second);
        }
    }
}

fn main() {
    let pair = Pair::new(5, 10);
    pair.cmp_display();  // largest: 10
}
```

---

## Lifetimes

### Why Lifetimes Exist

Rust's borrow checker ensures memory safety. Lifetimes tell the compiler how long references are valid. Most of the time, the compiler **infers** lifetimes automatically.

**The Problem:**
```rust
fn problematic() -> &String {
    let s = String::from("hello");
    &s  // ERROR! s is dropped after function returns
        // The reference would point to freed memory
}
```

**The Solution:**
```rust
fn fixed() -> String {
    let s = String::from("hello");
    s  // Return the String itself
}
```

### Lifetime Annotation Syntax

Lifetimes are denoted with `'a`, `'b`, etc.

```rust
// 'a is a lifetime parameter
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let s1 = String::from("hello");
    let s2 = "world";

    let result = longest(&s1, s2);
    println!("{}", result);
}
```

**What does `'a` mean?**
- The returned reference lives as long as both input references
- Both `x` and `y` must be valid for the lifetime `'a`

### Lifetime Elision Rules

You don't always need to write lifetimes! The compiler infers them in these cases:

**Rule 1: Each reference parameter gets its own lifetime**
```rust
fn foo(x: &i32) { }  // fn foo<'a>(x: &'a i32) { }
```

**Rule 2: If there's one input lifetime, it's assigned to the output**
```rust
fn foo(x: &str) -> &str { x }  // fn foo<'a>(x: &'a str) -> &'a str { x }
```

**Rule 3: If there's a `&self` parameter, it's assigned to output**
```rust
impl Foo {
    fn bar(&self) -> &str { }  // fn bar<'a>(&'a self) -> &'a str { }
}
```

**When you MUST write lifetimes:**
```rust
// Multiple input lifetimes — which one should the output reference?
fn longest(x: &str, y: &str) -> &str {
    //     ^^           ^^        ^^
    // Ambiguous! Must write:
}

// Solution:
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

### Lifetimes in Structs

When a struct holds a reference, it needs a lifetime parameter:

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect(".");

    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };

    println!("{}", excerpt.part);
}
```

**What this means:**
- The `ImportantExcerpt` cannot outlive the string it references
- Rust enforces this at compile time

```rust
// This won't compile:
fn broken() {
    let excerpt;
    {
        let novel = String::from("...");
        excerpt = ImportantExcerpt {
            part: &novel,
        };
    }  // novel is dropped here
    println!("{}", excerpt.part);  // ERROR: part is invalid
}
```

### Methods on Structs with Lifetimes

```rust
impl<'a> ImportantExcerpt<'a> {
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}
```

The lifetime rules mean `self.part` is valid as long as `self` is valid.

### The `'static` Lifetime

The `'static` lifetime means the reference lives for the entire program:

```rust
const GREETING: &'static str = "Hello, world!";

fn main() {
    let s: &'static str = "This is a string literal";
    println!("{}", s);  // Valid for entire program
}
```

**Who has `'static` lifetimes?**
- String literals (`"hello"`)
- Constants
- Statics

**Be careful with trait bounds:**
```rust
// Requires a 'static reference — not always what you want
fn print_static<T: std::fmt::Display + 'static>(val: T) {
    println!("{}", val);
}

// Usually you want:
fn print_any<T: std::fmt::Display>(val: &T) {
    println!("{}", val);
}
```

### Practical Lifetime Examples

**Example 1: Return the longer string**
```rust
fn longer<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() { s1 } else { s2 }
}
```

**Example 2: Filter references from a slice**
```rust
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}
```

**Example 3: No lifetime needed (thanks to elision)**
```rust
impl<'a> ImportantExcerpt<'a> {
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("{}", announcement);
        self.part  // Lifetime elision: output gets 'a from self
    }
}
```

### Lifetimes in Practice

**Most of the time you won't think about lifetimes** because:
1. The compiler infers them for you
2. They mostly show up in struct definitions
3. If you're passing owned types instead of references, you don't need lifetimes

```rust
// This works fine without any lifetime annotations
fn process(s: String) -> String {
    format!("Processed: {}", s)
}

// This needs lifetimes:
fn process<'a>(s: &'a str) -> &'a str {
    // Must return a reference to input
    &s[0..3]
}
```

---

## Common Patterns

### Combining Everything: A Generic Container

```rust
trait Summable: std::ops::Add<Output = Self> + Default + Copy {}

struct Container<T: Summable> {
    items: Vec<T>,
}

impl<T: Summable> Container<T> {
    fn new() -> Self {
        Container { items: Vec::new() }
    }

    fn add(&mut self, item: T) {
        self.items.push(item);
    }

    fn sum(&self) -> T {
        self.items.iter().fold(T::default(), |a, &b| a + b)
    }
}

fn main() {
    let mut nums: Container<i32> = Container::new();
    nums.add(1);
    nums.add(2);
    nums.add(3);
    println!("{}", nums.sum());  // 6
}
```

### Using Trait Objects for Heterogeneous Collections

```rust
trait Pet {
    fn speak(&self);
}

struct Dog;
impl Pet for Dog {
    fn speak(&self) { println!("Woof!"); }
}

struct Cat;
impl Pet for Cat {
    fn speak(&self) { println!("Meow!"); }
}

fn main() {
    let pets: Vec<Box<dyn Pet>> = vec![
        Box::new(Dog),
        Box::new(Cat),
        Box::new(Dog),
    ];

    for pet in pets {
        pet.speak();
    }
}
```

### Error Handling with Generics

```rust
fn divide<T: std::ops::Div<Output = T> + Copy>(a: T, b: T) -> Result<T, String> {
    // This is simplified; real division needs zero checks
    Ok(a / b)
}

fn main() {
    match divide(10, 2) {
        Ok(result) => println!("{}", result),
        Err(e) => println!("Error: {}", e),
    }
}
```

### Bounded Generic Methods

```rust
struct Cache<T> {
    value: T,
}

impl<T: Clone> Cache<T> {
    fn get_copy(&self) -> T {
        self.value.clone()
    }
}

impl<T: std::fmt::Display> Cache<T> {
    fn display(&self) {
        println!("{}", self.value);
    }
}
```

---

## Python to Rust Translation Guide

### Python ABC → Rust Trait

**Python:**
```python
from abc import ABC, abstractmethod

class Shape(ABC):
    @abstractmethod
    def area(self) -> float:
        pass

    @abstractmethod
    def perimeter(self) -> float:
        pass

class Circle(Shape):
    def __init__(self, radius: float):
        self.radius = radius

    def area(self) -> float:
        return 3.14159 * self.radius ** 2

    def perimeter(self) -> float:
        return 2 * 3.14159 * self.radius
```

**Rust:**
```rust
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}
```

### Python Type Hints → Rust Generics

**Python:**
```python
from typing import TypeVar, Generic, List

T = TypeVar('T')

def find_max(items: List[T]) -> T:
    return max(items)

class Stack(Generic[T]):
    def __init__(self):
        self.items: List[T] = []

    def push(self, item: T):
        self.items.append(item)

    def pop(self) -> T | None:
        return self.items.pop() if self.items else None
```

**Rust:**
```rust
fn find_max<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut max = items[0];
    for &item in &items[1..] {
        if item > max {
            max = item;
        }
    }
    max
}

struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack {
            items: Vec::new(),
        }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
}
```

### Python Protocols → Rust Traits

**Python:**
```python
from typing import Protocol

class Drawable(Protocol):
    def draw(self) -> None: ...

class Square:
    def draw(self) -> None:
        print("Drawing square")

def render(obj: Drawable) -> None:
    obj.draw()

render(Square())  # Works due to duck typing
```

**Rust:**
```rust
trait Drawable {
    fn draw(&self);
}

struct Square;

impl Drawable for Square {
    fn draw(&self) {
        println!("Drawing square");
    }
}

fn render(obj: &dyn Drawable) {
    obj.draw();
}

fn main() {
    render(&Square());
}
```

### Python `copy` → Rust `Clone`

**Python:**
```python
import copy

class Point:
    def __init__(self, x: int, y: int):
        self.x = x
        self.y = y

p1 = Point(1, 2)
p2 = copy.copy(p1)  # Shallow copy
p3 = copy.deepcopy(p1)  # Deep copy
```

**Rust:**
```rust
#[derive(Clone)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1.clone();  // Like Python's copy.copy()
    // let p3 = p1.clone(); would also work for deep copy
}
```

### Python References in Functions

**Python (implicit references):**
```python
def process_list(items: list[int]) -> None:
    items.append(100)  # Modifies the original list

my_list = [1, 2, 3]
process_list(my_list)
print(my_list)  # [1, 2, 3, 100]
```

**Rust (explicit ownership):**
```rust
fn process_list(items: &mut Vec<i32>) {
    items.push(100);  // Must explicitly take &mut
}

fn main() {
    let mut my_list = vec![1, 2, 3];
    process_list(&mut my_list);
    println!("{:?}", my_list);  // [1, 2, 3, 100]
}
```

---

## Key Takeaways

1. **Traits** are contracts for behavior — use them for polymorphism
2. **Generics** allow type-safe code reuse — the compiler generates specialized code
3. **Lifetimes** ensure references don't outlive their data — mostly inferred automatically
4. **Trait bounds** combine traits and generics — write powerful, flexible code
5. **Dynamic dispatch** (`&dyn Trait`) vs **static dispatch** (`impl Trait`) — choose based on needs

---

## Quick Reference

| Concept | Syntax | Use Case |
|---------|--------|----------|
| Trait definition | `trait Name { }` | Define behavior |
| Trait impl | `impl Trait for Type { }` | Add behavior to type |
| Generic function | `fn foo<T>(x: T) { }` | Work with multiple types |
| Trait bound | `fn foo<T: Trait>(x: T)` | Restrict to types with trait |
| Trait object | `&dyn Trait` | Runtime polymorphism |
| Impl trait | `fn foo() -> impl Trait` | Opaque return types |
| Lifetime | `fn foo<'a>(x: &'a T)` | Reference validity |
| Where clause | `where T: Trait` | Complex bounds |
| Supertrait | `trait Sub: Super { }` | Trait inheritance |
| Lifetime elision | implicit `'a` | Most references inferred |

