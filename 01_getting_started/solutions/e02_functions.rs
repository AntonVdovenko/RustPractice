/*
    SOLUTION 02: Functions - Parameters and Return Values

    All functions are implemented with correct signatures and logic.
*/

fn main() {
    // Test function 1: square
    println!("5 squared = {}", square(5));  // Output: 25

    // Test function 2: is_even
    println!("4 is even? {}", is_even(4));   // Output: true
    println!("7 is even? {}", is_even(7));   // Output: false

    // Test function 3: greet
    println!("{}", greet("Rust"));           // Output: Hello, Rust!

    // Test function 4: max
    println!("max(10, 20) = {}", max(10, 20));  // Output: 20
    println!("max(5, 3) = {}", max(5, 3));      // Output: 5

    // Test function 5: describe_number
    println!("{}", describe_number(0));       // Output: Zero
    println!("{}", describe_number(15));      // Output: Positive
    println!("{}", describe_number(-8));      // Output: Negative
}

// Function 1: Square a number
fn square(n: i32) -> i32 {
    n * n
}

// Function 2: Check if even
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

// Function 3: Greet a person
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

// Function 4: Return maximum of two numbers
fn max(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

// Function 5: Describe a number
fn describe_number(n: i32) -> String {
    if n == 0 {
        String::from("Zero")
    } else if n > 0 {
        String::from("Positive")
    } else {
        String::from("Negative")
    }
}
