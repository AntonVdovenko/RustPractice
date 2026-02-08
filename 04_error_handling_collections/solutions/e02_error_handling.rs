// Solution 02: Custom Error Types

use std::fmt;
use std::error::Error;
use std::num::ParseIntError;

#[derive(Debug)]
struct ScoreParseError {
    input: String,
    reason: String,
}

impl fmt::Display for ScoreParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Failed to parse '{}': {}", self.input, self.reason)
    }
}

impl Error for ScoreParseError {}

impl From<ParseIntError> for ScoreParseError {
    fn from(err: ParseIntError) -> Self {
        ScoreParseError {
            input: String::new(),
            reason: err.to_string(),
        }
    }
}

impl From<String> for ScoreParseError {
    fn from(reason: String) -> Self {
        ScoreParseError {
            input: String::new(),
            reason,
        }
    }
}

fn parse_score(s: &str) -> Result<i32, ScoreParseError> {
    let score = s.parse::<i32>()?;

    if score < 0 || score > 100 {
        Err(ScoreParseError {
            input: s.to_string(),
            reason: "score outside valid range 0-100".to_string(),
        })
    } else {
        Ok(score)
    }
}

fn parse_and_average(s1: &str, s2: &str) -> Result<f64, ScoreParseError> {
    let score1 = parse_score(s1)?;
    let score2 = parse_score(s2)?;

    if score1 == 0 || score2 == 0 {
        Err("Score cannot be zero".to_string().into())
    } else {
        Ok((score1 as f64 + score2 as f64) / 2.0)
    }
}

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
