// Exercise 03: Slices
//
// Work with string slices and array slices. Understand:
// - How slices borrow parts of collections
// - String slices: &str
// - Array/Vector slices: &[T]
// - Why slices are more flexible than owning collections

// EXERCISE 1: Basic String Slicing
fn exercise_1() {
    let s = String::from("hello world");

    // Create a slice of the first 5 characters
    let slice = &s[0..5];
    println!("slice: {}", slice);  // Should print "hello"

    // Create a slice of the last 5 characters
    let world = &s[6..11];
    println!("world: {}", world);  // Should print "world"

    // Can we still use s?
    println!("s: {}", s);
}

// EXERCISE 2: Slice Shortcuts
fn exercise_2() {
    let s = String::from("hello world");

    // Slice from start
    let hello = &s[..5];
    println!("hello: {}", hello);

    // Slice to end
    let world = &s[6..];
    println!("world: {}", world);

    // Entire string
    let all = &s[..];
    println!("all: {}", all);
}

// EXERCISE 3: Slice is a Borrow
fn exercise_3() {
    let s = String::from("hello world");

    let word = &s[0..5];
    println!("word: {}", word);

    // s is still owned by us, just borrowed by word
    println!("s: {}", s);
}

// EXERCISE 4: Function Accepting String Slice
fn exercise_4() {
    let s = String::from("hello world");

    // This function should take a &str (string slice)
    let word = first_word(s);  // ERROR: should pass &str, not String
    println!("first word: {}", word);
}

// Find the first word in a string
fn first_word(s: String) -> String {  // Change to accept &str and return &str
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return s[0..i].to_string();  // Change to return slice
        }
    }
    s.to_string()  // Change to return slice
}

// EXERCISE 5: Vector Slices
fn exercise_5() {
    let v = vec![1, 2, 3, 4, 5];

    // Create a slice of the middle elements
    let slice = &v[1..4];  // Should be [2, 3, 4]
    println!("slice: {:?}", slice);

    // Can we still use v?
    println!("v: {:?}", v);
}

// EXERCISE 6: Function Taking Array Slice
fn exercise_6() {
    let v = vec![1, 2, 3, 4, 5];

    // This function should take a &[i32] (array/vector slice)
    let sum = sum_all(v);  // ERROR: should pass &[i32], not Vec
    println!("sum: {}", sum);

    // After calling sum_all, we should still own v
    println!("v: {:?}", v);
}

fn sum_all(v: Vec<i32>) -> i32 {  // Change to accept &[i32]
    v.iter().sum()
}

// EXERCISE 7: Flexible Slice Parameters
fn exercise_7() {
    let v = vec![1, 2, 3, 4, 5];

    // This function should work with:
    // - A vector slice
    // - An array slice
    // - A literal array

    let vec_sum = sum_slice(&v);
    let array_sum = sum_slice(&[10, 20, 30]);
    let literal_sum = sum_slice(&[100, 200]);

    println!("vec_sum: {}", vec_sum);
    println!("array_sum: {}", array_sum);
    println!("literal_sum: {}", literal_sum);

    // And v is still valid
    println!("v: {:?}", v);
}

fn sum_slice(slice: &[i32]) -> i32 {
    slice.iter().sum()
}

// EXERCISE 8: Mutable Slices
fn exercise_8() {
    let mut v = vec![1, 2, 3, 4, 5];

    // This function should modify elements in a slice
    double_elements(&mut v);  // Pass mutable slice

    println!("v: {:?}", v);
}

fn double_elements(slice: &mut [i32]) {  // Mutable slice
    for elem in slice {
        *elem *= 2;  // Dereference to modify
    }
}

// EXERCISE 9: String Slice Type Matching
fn exercise_9() {
    let s = String::from("hello world");

    // This function should work with both &String and &str
    describe_string(&s);
    describe_string("literal string");
}

fn describe_string(s: &str) {  // Use &str, more flexible
    println!("String: {}", s);
}

// EXERCISE 10: Returning Slices
fn exercise_10() {
    let s = String::from("hello world");

    let word = get_first_word(&s);
    println!("first word: {}", word);

    // s is still valid
    println!("s: {}", s);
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

// EXERCISE 11: Slicing Across Ownership
fn exercise_11() {
    let original = String::from("hello world");

    // Take a slice
    let slice1 = &original[0..5];
    let slice2 = &original[6..];

    println!("slice1: {}", slice1);
    println!("slice2: {}", slice2);

    // original is still owned by us
    println!("original: {}", original);
}

// EXERCISE 12: Array Slices (not just vectors)
fn exercise_12() {
    let arr = [1, 2, 3, 4, 5];

    // Array slice
    let slice = &arr[1..4];
    println!("slice: {:?}", slice);

    // Pass to function
    let sum = sum_slice(slice);
    println!("sum: {}", sum);

    // arr is still valid (Copy type)
    println!("arr: {:?}", arr);
}

fn main() {
    println!("Uncomment exercises one at a time and fix them!");
    println!("Start with exercise_1()");

    // Uncomment each exercise to work on it:
    // exercise_1();
    // exercise_2();
    // exercise_3();
    // exercise_4();
    // exercise_5();
    // exercise_6();
    // exercise_7();
    // exercise_8();
    // exercise_9();
    // exercise_10();
    // exercise_11();
    // exercise_12();
}
