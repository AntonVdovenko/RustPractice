// Solution 01: Working with Result<T, E>

fn parse_score(s: &str) -> Result<i32, String> {
    let score = s.parse::<i32>()
        .map_err(|_| format!("'{}' is not a valid integer", s))?;

    if score < 0 || score > 100 {
        Err(format!("Score {} is outside range 0-100", score))
    } else {
        Ok(score)
    }
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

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

    parse_score(s)
        .and_then(double_score)
        .and_then(validate_high)
}

fn parse_and_divide(a_str: &str, b_str: &str) -> Result<i32, String> {
    let a = a_str.parse::<i32>()
        .map_err(|_| format!("Failed to parse '{}' as integer", a_str))?;
    let b = b_str.parse::<i32>()
        .map_err(|_| format!("Failed to parse '{}' as integer", b_str))?;
    divide(a, b)
}

fn parse_score_descriptive(s: &str) -> Result<i32, String> {
    parse_score(s)
        .map_err(|_| format!("Invalid score input '{}': expected integer 0-100", s))
}

fn parse_score_with_default(s: &str) -> i32 {
    parse_score(s).unwrap_or_else(|err| {
        eprintln!("Warning: {}", err);
        50
    })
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
