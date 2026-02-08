// Exercise 02: Custom Error Types
// Create custom error types and implement Error trait

use std::fmt;
use std::error::Error;
use std::num::ParseIntError;

// TODO 1: Define a custom error type for score parsing
// Fields: input (String), reason (String)
// Derive Debug
#[derive(Debug)]
struct ScoreParseError {
    // TODO: Add fields
}

// TODO 2: Implement Display for ScoreParseError
// Format: "Failed to parse 'INPUT': REASON"
impl fmt::Display for ScoreParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!("Implement Display")
    }
}

// TODO 3: Implement Error trait for ScoreParseError
// (Just need the impl block, no methods to implement)
impl Error for ScoreParseError {}

// TODO 4: Implement From<ParseIntError> for ScoreParseError
// This allows automatic conversion when using ? with .parse()
impl From<ParseIntError> for ScoreParseError {
    fn from(err: ParseIntError) -> Self {
        todo!("Convert ParseIntError to ScoreParseError")
    }
}

// TODO 5: Implement From<String> for ScoreParseError
// Allows converting String errors to ScoreParseError
impl From<String> for ScoreParseError {
    fn from(reason: String) -> Self {
        todo!("Create ScoreParseError from a reason string")
    }
}

// TODO 6: Write parse_score using the custom error type
// Return ScoreParseError if parsing fails or value is outside 0-100
fn parse_score(s: &str) -> Result<i32, ScoreParseError> {
    todo!("Parse and validate, using ? to propagate errors")
}

// TODO 7: Write a function that uses ? with the custom error
// This function should:
// - Parse two scores using parse_score
// - Verify both are not zero (custom error: "Score cannot be zero")
// - Return their average
fn parse_and_average(s1: &str, s2: &str) -> Result<f64, ScoreParseError> {
    todo!("Parse both, check for zeros, return average")
}

// TODO 8: Bonus - Create another error type for validation
#[derive(Debug)]
struct ValidationError {
    message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Validation error: {}", self.message)
    }
}

impl Error for ValidationError {}

// Enum to combine multiple error types
#[derive(Debug)]
enum CombinedError {
    ParseError(ScoreParseError),
    ValidationError(ValidationError),
}

impl fmt::Display for CombinedError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CombinedError::ParseError(e) => write!(f, "{}", e),
            CombinedError::ValidationError(e) => write!(f, "{}", e),
        }
    }
}

impl Error for CombinedError {}

impl From<ScoreParseError> for CombinedError {
    fn from(err: ScoreParseError) -> Self {
        CombinedError::ParseError(err)
    }
}

impl From<ValidationError> for CombinedError {
    fn from(err: ValidationError) -> Self {
        CombinedError::ValidationError(err)
    }
}

fn main() {
    println!("=== Exercise 02: Custom Error Types ===\n");

    // Test parse_score
    println!("Testing parse_score:");
    println!("  '42': {:?}", parse_score("42"));
    println!("  '150': {:?}", parse_score("150"));
    println!("  'invalid': {:?}", parse_score("invalid"));

    // Test parse_and_average
    println!("\nTesting parse_and_average:");
    println!("  '40', '60': {:?}", parse_and_average("40", "60"));
    println!("  '0', '50': {:?}", parse_and_average("0", "50"));
    println!("  'bad', '50': {:?}", parse_and_average("bad", "50"));

    // Test error display
    println!("\nTesting error display:");
    if let Err(e) = parse_score("invalid") {
        println!("Error message: {}", e);
    }
}
