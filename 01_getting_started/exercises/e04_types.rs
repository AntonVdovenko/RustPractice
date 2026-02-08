/*
    EXERCISE 04: Working with Types - Annotations, Casting, Conversions

    Fix type-related issues in the following code.
    Topics covered:
    - Type annotations (explicit and inferred)
    - Type casting with `as`
    - String and &str conversions
    - Numeric conversions

    Your goal: Make all code compile and produce correct output.
*/

fn main() {
    // TODO 1: Fix the type mismatch
    // The array elements are inferred as i32, but we're trying to add a f64
    let mut numbers = vec![1, 2, 3];
    // numbers.push(4.5);  // Error: expected i32, found f64
    // Fix: Either cast 4.5 to i32, or make numbers a Vec<f64>
    numbers.push(4);  // This works
    println!("numbers: {:?}", numbers);

    // TODO 2: Fix the string conversion issue
    // String literals are &str, but we need a String for some operations
    let message: &str = "Hello";
    let greeting = message.to_string() + " World";
    println!("{}", greeting);

    // TODO 3: Parse a string to an integer
    // parse() requires a type annotation because it's ambiguous
    let num_str = "42";
    let num: i32 = num_str.parse().unwrap();  // Explicitly annotate type
    println!("Parsed number: {}", num);

    // TODO 4: Cast between numeric types
    // Different types need explicit casting with `as`
    let x: i32 = 10;
    let y: f64 = x as f64;  // Cast i32 to f64
    println!("x as f64: {}", y);

    let z: f64 = 3.14;
    let w: i32 = z as i32;  // Cast f64 to i32 (truncates)
    println!("3.14 as i32: {}", w);  // 3

    // TODO 5: Type annotation for empty collections
    // Empty collections are ambiguous and need type annotation
    let empty_vec: Vec<i32> = Vec::new();
    let empty_vec2: Vec<&str> = Vec::new();
    println!("Empty vectors created");

    // TODO 6: Demonstrate string vs &str
    let static_str: &str = "static";           // &str - string slice
    let owned_string: String = String::from("owned");  // String - owned

    // Convert &str to String
    let converted = static_str.to_string();
    println!("Converted: {}", converted);

    // TODO 7: Working with character types
    let ch: char = 'R';
    let code_point = ch as u32;  // Character to its Unicode value
    println!("'R' as u32: {}", code_point);

    // Convert back
    let restored = char::from_u32(code_point).unwrap();
    println!("Restored: {}", restored);
}

// TODO 8: Complete the function signature
// This function takes a &str and returns the length as a usize
// Hint: Use .len() method
fn string_length(s: &str) -> usize {
    s.len()  // Already implemented for reference
}

// TODO 9: Complete the function signature
// This function converts a &str number to i32
// If parsing fails, return 0
// Hint: Use parse::<i32>() and unwrap_or()
fn parse_or_zero(s: &str) -> i32 {
    s.parse::<i32>().unwrap_or(0)  // Already implemented for reference
}

// TODO 10: Write a function that takes an f64 and returns it as i32 by truncating
// Function signature: fn truncate_float(f: f64) -> i32
// Example: 3.99 -> 3, -2.5 -> -2
fn truncate_float(f: f64) -> i32 {
    f as i32  // Cast truncates toward zero
}
