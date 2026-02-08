/*
    EXERCISE 02: Functions - Parameters and Return Values

    Complete the following function signatures and implementations.
    Each function has a TODO comment explaining what it should do.

    Your goal: Make all functions compile and produce correct results.
*/

fn main() {
    // Test function 1: square
    println!("5 squared = {}", square(5));  // Expected: 25

    // Test function 2: is_even
    println!("4 is even? {}", is_even(4));   // Expected: true
    println!("7 is even? {}", is_even(7));   // Expected: false

    // Test function 3: greet
    println!("{}", greet("Rust"));           // Expected: "Hello, Rust!"

    // Test function 4: max
    println!("max(10, 20) = {}", max(10, 20));  // Expected: 20
    println!("max(5, 3) = {}", max(5, 3));      // Expected: 5

    // Test function 5: describe_number
    println!("{}", describe_number(0));       // Expected: "Zero"
    println!("{}", describe_number(15));      // Expected: "Positive"
    println!("{}", describe_number(-8));      // Expected: "Negative"
}

// TODO 1: Write a function that takes an i32 and returns its square
// Function name: square
// Parameters: n (i32)
// Return type: i32
// Body: return n * n
fn square(n: i32) -> i32 {
    // TODO: Implement this
    0  // Placeholder
}

// TODO 2: Write a function that checks if a number is even
// Function name: is_even
// Parameters: n (i32)
// Return type: bool
// Body: return true if n % 2 == 0, false otherwise
fn is_even(n: i32) -> bool {
    // TODO: Implement this
    false  // Placeholder
}

// TODO 3: Write a function that greets a person
// Function name: greet
// Parameters: name (&str)
// Return type: String
// Body: return "Hello, {name}!" using format!() macro
fn greet(name: &str) -> String {
    // TODO: Implement this
    String::new()  // Placeholder
}

// TODO 4: Write a function that returns the maximum of two numbers
// Function name: max
// Parameters: a (i32), b (i32)
// Return type: i32
// Body: return the larger of a and b
fn max(a: i32, b: i32) -> i32 {
    // TODO: Implement this
    0  // Placeholder
}

// TODO 5: Write a function that describes a number as "Zero", "Positive", or "Negative"
// Function name: describe_number
// Parameters: n (i32)
// Return type: String
// Hint: Use if/else expressions
fn describe_number(n: i32) -> String {
    // TODO: Implement this
    String::new()  // Placeholder
}
