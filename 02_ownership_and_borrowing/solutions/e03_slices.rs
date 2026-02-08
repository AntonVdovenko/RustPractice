// SOLUTION: Exercise 03 - Slices
//
// These solutions show how to work with string slices and array slices.

// EXERCISE 1: Basic String Slicing (FIXED)
fn exercise_1() {
    let s = String::from("hello world");

    // Create a slice of the first 5 characters
    let slice = &s[0..5];
    println!("slice: {}", slice);  // Prints: "hello"

    // Create a slice of the last 5 characters
    let world = &s[6..11];
    println!("world: {}", world);  // Prints: "world"

    // We can still use s because we only borrowed it
    println!("s: {}", s);

    // EXPLANATION:
    // &s[0..5] creates a string slice - a reference to characters 0-4
    // The slice doesn't own the data; it borrows from s
    // s is still owned by us, just temporarily borrowed by the slices
}

// EXERCISE 2: Slice Shortcuts (FIXED)
fn exercise_2() {
    let s = String::from("hello world");

    // Slice from start (.. means from beginning)
    let hello = &s[..5];
    println!("hello: {}", hello);

    // Slice to end (.. means to the end)
    let world = &s[6..];
    println!("world: {}", world);

    // Entire string
    let all = &s[..];
    println!("all: {}", all);

    // EXPLANATION:
    // These shorthand notations are convenient:
    // [..n] means [0..n] - from start to n
    // [n..] means [n..len] - from n to end
    // [..] means [0..len] - entire collection
}

// EXERCISE 3: Slice is a Borrow (FIXED)
fn exercise_3() {
    let s = String::from("hello world");

    let word = &s[0..5];
    println!("word: {}", word);

    // s is STILL OWNED BY US
    // word is just borrowing part of it
    println!("s: {}", s);

    // EXPLANATION:
    // Key insight: A slice is a REFERENCE to data you don't own
    // Creating a slice doesn't change ownership of s
    // s still owns the entire String
    // word is a temporary borrow of part of it
}

// EXERCISE 4: Function Accepting String Slice (FIXED)
fn exercise_4() {
    let s = String::from("hello world");

    // FIXED: Pass a reference to the string
    let word = first_word(&s);  // Fixed: &s instead of s
    println!("first word: {}", word);

    // s is still valid!
    println!("s: {}", s);
}

// FIXED: Accept &str, return &str
fn first_word(s: &str) -> &str {  // Changed signature
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];  // Return a slice
        }
    }
    &s[..]  // Return entire string as slice
}

// EXPLANATION:
// This function should:
// 1. Accept &str (string slice), not String
// 2. Return &str (string slice), not String
// Why? Because:
// - If we took ownership, we couldn't use the string after calling the function
// - Borrowing is more flexible (works with &String, &str, slices, literals)
// - We're not modifying, so borrowing is appropriate
// - Returning a slice is efficient (no allocation)

// EXERCISE 5: Vector Slices (FIXED)
fn exercise_5() {
    let v = vec![1, 2, 3, 4, 5];

    // Create a slice of the middle elements
    let slice = &v[1..4];  // [2, 3, 4]
    println!("slice: {:?}", slice);

    // We can still use v because we only borrowed it
    println!("v: {:?}", v);

    // EXPLANATION:
    // Vector slices work just like string slices
    // &v[1..4] is a slice of type &[i32]
    // It borrows elements at indices 1, 2, 3 (not 4)
    // v is still owned and valid
}

// EXERCISE 6: Function Taking Array Slice (FIXED)
fn exercise_6() {
    let v = vec![1, 2, 3, 4, 5];

    // FIXED: Pass a slice (&[i32]) instead of vector
    let sum = sum_all(&v);  // Fixed: &v instead of v
    println!("sum: {}", sum);

    // FIXED: v is still valid!
    println!("v: {:?}", v);
}

// FIXED: Accept &[i32], not Vec<i32>
fn sum_all(v: &[i32]) -> i32 {  // Changed signature
    v.iter().sum()
}

// EXPLANATION:
// &[i32] is more flexible than Vec<i32>:
// - Works with borrowed vectors (&vec)
// - Works with array slices (&[1, 2, 3])
// - Works with literal arrays
// - Works with parts of vectors (&vec[1..3])
//
// Rule: Use &[T] in function signatures, not Vec<T> or &Vec<T>

// EXERCISE 7: Flexible Slice Parameters (FIXED)
fn exercise_7() {
    let v = vec![1, 2, 3, 4, 5];

    // All of these work with the same function!
    let vec_sum = sum_slice(&v);           // Vector borrowed
    let array_sum = sum_slice(&[10, 20, 30]);  // Array literal
    let literal_sum = sum_slice(&[100, 200]);  // Another literal
    let partial_sum = sum_slice(&v[1..3]); // Slice of vector

    println!("vec_sum: {}", vec_sum);
    println!("array_sum: {}", array_sum);
    println!("literal_sum: {}", literal_sum);
    println!("partial_sum: {}", partial_sum);

    // And v is still valid
    println!("v: {:?}", v);

    // EXPLANATION:
    // By using &[i32], our function accepts many different types:
    // - &Vec<i32> - coerces to &[i32]
    // - &[i32] - array slice directly
    // - &[i32; N] - fixed-size array reference coerces to &[i32]
    //
    // This is the power of slices: they're the common interface
    // for sequential data without caring about ownership or allocation.
}

fn sum_slice(slice: &[i32]) -> i32 {
    slice.iter().sum()
}

// EXERCISE 8: Mutable Slices (FIXED)
fn exercise_8() {
    let mut v = vec![1, 2, 3, 4, 5];

    double_elements(&mut v);  // Pass mutable slice

    println!("v: {:?}", v);  // [2, 4, 6, 8, 10]
}

fn double_elements(slice: &mut [i32]) {  // Mutable slice
    for elem in slice {
        *elem *= 2;  // Dereference and modify
    }
}

// EXPLANATION:
// &mut [T] is a mutable slice
// It allows you to modify elements in place
// The loop variable 'elem' is a mutable reference to each element
// *elem dereferences it to modify the actual value
//
// This demonstrates that slices can be mutable too!

// EXERCISE 9: String Slice Type Matching (FIXED)
fn exercise_9() {
    let s = String::from("hello world");

    describe_string(&s);        // &String works
    describe_string("literal");  // &str works

    // EXPLANATION:
    // By using &str in the function signature, we accept:
    // - &String (coerces to &str)
    // - &str (directly)
    // - String slices (&s[0..5])
    // - String literals
    //
    // This is why &str is better than &String for parameters
}

fn describe_string(s: &str) {  // Use &str, not &String
    println!("String: {}", s);
}

// EXERCISE 10: Returning Slices (FIXED)
fn exercise_10() {
    let s = String::from("hello world");

    let word = get_first_word(&s);
    println!("first word: {}", word);

    // s is still valid - we borrowed, didn't move
    println!("s: {}", s);

    // EXPLANATION:
    // This function returns a &str (slice) from the input
    // The returned reference borrows from the input
    // This is safe because the returned reference can't outlive the input
    // (We'll formalize this with lifetimes in Module 03)
}

fn get_first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

// EXERCISE 11: Slicing Across Ownership (FIXED)
fn exercise_11() {
    let original = String::from("hello world");

    // Take multiple slices
    let slice1 = &original[0..5];
    let slice2 = &original[6..];

    println!("slice1: {}", slice1);
    println!("slice2: {}", slice2);

    // original is still owned by us
    println!("original: {}", original);

    // EXPLANATION:
    // We can create multiple immutable slices from the same string
    // All of them borrow from original
    // original remains the owner
    // We can use original and all the slices together
    //
    // This demonstrates one of the key benefits of borrowing:
    // multiple references to data without losing ownership
}

// EXERCISE 12: Array Slices (FIXED)
fn exercise_12() {
    let arr = [1, 2, 3, 4, 5];

    // Array slice - works just like vector slice
    let slice = &arr[1..4];  // [2, 3, 4]
    println!("slice: {:?}", slice);

    // Pass to function
    let sum = sum_slice(slice);
    println!("sum: {}", sum);

    // arr is still valid (arrays are Copy-like for this purpose)
    println!("arr: {:?}", arr);

    // EXPLANATION:
    // Arrays can be sliced just like vectors
    // The slice type is still &[i32], same as vector slices
    // This is why &[T] is so powerful - it works with both
    //
    // Key insight: Whether you're working with:
    // - Vec<i32>
    // - [i32; 5]
    // - &[i32]
    //
    // They can all be passed as &[i32] to functions!
}

fn main() {
    println!("Slices Solutions\n");

    println!("Exercise 1: Basic String Slicing");
    exercise_1();
    println!();

    println!("Exercise 2: Slice Shortcuts");
    exercise_2();
    println!();

    println!("Exercise 3: Slice is a Borrow");
    exercise_3();
    println!();

    println!("Exercise 4: Function Accepting String Slice");
    exercise_4();
    println!();

    println!("Exercise 5: Vector Slices");
    exercise_5();
    println!();

    println!("Exercise 6: Function Taking Array Slice");
    exercise_6();
    println!();

    println!("Exercise 7: Flexible Slice Parameters");
    exercise_7();
    println!();

    println!("Exercise 8: Mutable Slices");
    exercise_8();
    println!();

    println!("Exercise 9: String Slice Type Matching");
    exercise_9();
    println!();

    println!("Exercise 10: Returning Slices");
    exercise_10();
    println!();

    println!("Exercise 11: Slicing Across Ownership");
    exercise_11();
    println!();

    println!("Exercise 12: Array Slices");
    exercise_12();
}
