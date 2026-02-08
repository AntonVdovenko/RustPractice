/*
    SOLUTION 04: Working with Types

    Demonstrates type annotations, casting, and conversions.
*/

fn main() {
    // Example 1: Vector with type annotation
    let mut numbers: Vec<i32> = vec![1, 2, 3];
    numbers.push(4);
    println!("numbers: {:?}", numbers);

    // Example 2: String conversion
    let message: &str = "Hello";
    let greeting = message.to_string() + " World";
    println!("{}", greeting);

    // Example 3: Parse string to integer
    let num_str = "42";
    let num: i32 = num_str.parse().unwrap();
    println!("Parsed number: {}", num);

    // Example 4: Cast between numeric types
    let x: i32 = 10;
    let y: f64 = x as f64;
    println!("x as f64: {}", y);

    let z: f64 = 3.14;
    let w: i32 = z as i32;
    println!("3.14 as i32: {}", w);

    // Example 5: Type annotation for empty collections
    let empty_vec: Vec<i32> = Vec::new();
    let empty_vec2: Vec<&str> = Vec::new();
    println!("Empty vectors created");

    // Example 6: String vs &str
    let static_str: &str = "static";
    let owned_string: String = String::from("owned");

    let converted = static_str.to_string();
    println!("Converted: {}", converted);

    // Example 7: Character type operations
    let ch: char = 'R';
    let code_point = ch as u32;
    println!("'R' as u32: {}", code_point);

    let restored = char::from_u32(code_point).unwrap();
    println!("Restored: {}", restored);

    // Test helper functions
    println!("\nHelper functions:");
    println!("Length of 'hello': {}", string_length("hello"));
    println!("Parse '123': {}", parse_or_zero("123"));
    println!("Parse 'abc': {}", parse_or_zero("abc"));
    println!("Truncate 3.99: {}", truncate_float(3.99));
    println!("Truncate -2.5: {}", truncate_float(-2.5));
}

// Helper function: String length
fn string_length(s: &str) -> usize {
    s.len()
}

// Helper function: Parse with default
fn parse_or_zero(s: &str) -> i32 {
    s.parse::<i32>().unwrap_or(0)
}

// Helper function: Truncate float to int
fn truncate_float(f: f64) -> i32 {
    f as i32
}
