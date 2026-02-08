// Exercise 01: Working with Result<T, E>
// Write functions that return Result and practice error propagation

// TODO 1: Parse a score (0-100) and return Result<i32, String>
// - If parsing fails, return an error message
// - If the value is outside 0-100, return an error message
// Return Ok(score) if valid
fn parse_score(s: &str) -> Result<i32, String> {
    todo!("Parse string to i32, validate range 0-100")
}

// TODO 2: Divide two numbers safely
// - Return Err if divisor is 0
// - Return Ok(result) otherwise
fn divide(a: i32, b: i32) -> Result<i32, String> {
    todo!("Implement safe division")
}

// TODO 3: Chain multiple operations using and_then
// Parse a score, then double it, then check if it's > 100
// Return descriptive errors for each failure point
fn parse_and_validate(s: &str) -> Result<i32, String> {
    fn double_score(score: i32) -> Result<i32, String> {
        Ok(score * 2)
    }

    fn validate_high(score: i32) -> Result<i32, String> {
        if score > 100 {
            Err("Score too high after doubling".to_string())
        } else {
            Ok(score)
        }
    }

    todo!("Chain parse_score -> double_score -> validate_high using and_then")
}

// TODO 4: Use the ? operator to propagate errors
// This function should parse two strings and divide them
// If either fails, return the error immediately
fn parse_and_divide(a_str: &str, b_str: &str) -> Result<i32, String> {
    // Use ? to propagate errors
    todo!("Parse a_str and b_str, then divide")
}

// TODO 5: Transform errors with map_err
// Parse a score, but if it fails, return a more descriptive message
fn parse_score_descriptive(s: &str) -> Result<i32, String> {
    todo!("Parse and map any error to a descriptive message")
}

// TODO 6: Use unwrap_or_else for fallback with side effects
// Parse a score, but log a warning and use 50 as default if it fails
fn parse_score_with_default(s: &str) -> i32 {
    todo!("Parse with unwrap_or_else, printing a warning on error")
}

fn main() {
    println!("=== Exercise 01: Result<T, E> ===\n");

    // Test parse_score
    println!("Testing parse_score:");
    println!("  '42': {:?}", parse_score("42"));
    println!("  '150': {:?}", parse_score("150"));
    println!("  'invalid': {:?}", parse_score("invalid"));

    // Test divide
    println!("\nTesting divide:");
    println!("  10 / 2: {:?}", divide(10, 2));
    println!("  10 / 0: {:?}", divide(10, 0));

    // Test parse_and_validate
    println!("\nTesting parse_and_validate:");
    println!("  '25': {:?}", parse_and_validate("25"));
    println!("  '60': {:?}", parse_and_validate("60"));
    println!("  'invalid': {:?}", parse_and_validate("invalid"));

    // Test parse_and_divide
    println!("\nTesting parse_and_divide:");
    println!("  '20' / '4': {:?}", parse_and_divide("20", "4"));
    println!("  'invalid' / '4': {:?}", parse_and_divide("invalid", "4"));
    println!("  '20' / '0': {:?}", parse_and_divide("20", "0"));

    // Test parse_score_descriptive
    println!("\nTesting parse_score_descriptive:");
    println!("  'invalid': {:?}", parse_score_descriptive("invalid"));

    // Test parse_score_with_default
    println!("\nTesting parse_score_with_default:");
    println!("  '80': {}", parse_score_with_default("80"));
    println!("  'oops': {}", parse_score_with_default("oops"));
}
