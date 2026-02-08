// Solution 02: Advanced Test Patterns
// Complete implementation with various testing techniques

pub mod string_utils {
    /// Splits a string into lines and counts non-empty lines.
    pub fn count_lines(text: &str) -> usize {
        text.lines().filter(|line| !line.trim().is_empty()).count()
    }

    /// Parses a positive integer from a string.
    /// Panics if the string is not a valid positive integer.
    pub fn parse_positive_int(s: &str) -> i32 {
        let num: i32 = s.parse().expect("Not a valid integer");
        if num <= 0 {
            panic!("Number must be positive, got {}", num);
        }
        num
    }

    /// Tries to parse an integer, returning Result instead of panicking.
    pub fn try_parse_positive_int(s: &str) -> Result<i32, String> {
        let num: i32 = s.parse().map_err(|_| "Not a valid integer".to_string())?;
        if num <= 0 {
            Err("Number must be positive".to_string())
        } else {
            Ok(num)
        }
    }

    /// Finds the longest word in a string.
    pub fn longest_word(text: &str) -> Option<&str> {
        text.split_whitespace().max_by_key(|word| word.len())
    }

    /// Creates a greeting message. Panics if name is empty.
    pub fn greet(name: &str) -> String {
        if name.is_empty() {
            panic!("Name cannot be empty");
        }
        format!("Hello, {}!", name)
    }
}

#[cfg(test)]
mod tests {
    use super::string_utils::*;

    // ========== Test Helpers ==========

    /// Helper function to create test data
    fn create_multiline_text() -> &'static str {
        "Line 1\n\nLine 2\n\n\nLine 3\n"
    }

    /// Helper to validate a result with error handling
    fn assert_ok_equals<T: PartialEq + std::fmt::Debug>(
        result: Result<T, String>,
        expected: T,
    ) {
        match result {
            Ok(val) => assert_eq!(val, expected),
            Err(e) => panic!("Expected Ok, got Err: {}", e),
        }
    }

    // ========== Basic Tests ==========

    #[test]
    fn test_count_lines_single_line() {
        assert_eq!(count_lines("Hello world"), 1);
    }

    #[test]
    fn test_count_lines_multiple_lines() {
        assert_eq!(count_lines("Line 1\nLine 2\nLine 3"), 3);
    }

    #[test]
    fn test_count_lines_with_empty_lines() {
        let text = "Line 1\n\nLine 2\n\n\nLine 3";
        assert_eq!(count_lines(text), 3);
    }

    #[test]
    fn test_count_lines_only_whitespace() {
        let text = "   \n\n   \n  ";
        assert_eq!(count_lines(text), 0);
    }

    #[test]
    fn test_longest_word_single_word() {
        assert_eq!(longest_word("hello"), Some("hello"));
    }

    #[test]
    fn test_longest_word_multiple_words() {
        assert_eq!(longest_word("the quick brown fox"), Some("quick"));
    }

    #[test]
    fn test_longest_word_empty_string() {
        assert_eq!(longest_word(""), None);
    }

    #[test]
    fn test_longest_word_equal_lengths() {
        // When words have equal length, any one could be returned
        let result = longest_word("cat dog rat");
        assert!(result.is_some());
        assert_eq!(result.unwrap().len(), 3);
    }

    // ========== Tests with #[should_panic] ==========

    #[test]
    #[should_panic]
    fn test_parse_positive_int_negative_panics() {
        parse_positive_int("-5");
    }

    #[test]
    #[should_panic]
    fn test_parse_positive_int_zero_panics() {
        parse_positive_int("0");
    }

    #[test]
    #[should_panic]
    fn test_parse_positive_int_invalid_panics() {
        parse_positive_int("not_a_number");
    }

    #[test]
    #[should_panic]
    fn test_greet_empty_name_panics() {
        greet("");
    }

    #[test]
    #[should_panic(expected = "must be positive")]
    fn test_parse_positive_int_specific_panic_message() {
        parse_positive_int("-10");
    }

    // ========== Result-Returning Tests ==========

    #[test]
    fn test_try_parse_valid_positive() -> Result<(), String> {
        let result = try_parse_positive_int("42")?;
        assert_eq!(result, 42);
        Ok(())
    }

    #[test]
    fn test_try_parse_zero_returns_error() {
        let result = try_parse_positive_int("0");
        assert!(result.is_err());
    }

    #[test]
    fn test_try_parse_negative_returns_error() {
        let result = try_parse_positive_int("-5");
        assert!(result.is_err());
    }

    #[test]
    fn test_try_parse_invalid_string_returns_error() {
        let result = try_parse_positive_int("abc");
        assert!(result.is_err());
    }

    #[test]
    fn test_try_parse_large_positive() -> Result<(), String> {
        let result = try_parse_positive_int("999999")?;
        assert!(result > 0);
        Ok(())
    }

    // ========== Parameterized-Style Tests using Macros ==========

    macro_rules! test_parse_cases {
        ($($input:expr, $expected_ok:expr),+) => {
            $(
                {
                    let result = try_parse_positive_int($input);
                    if $expected_ok {
                        assert!(result.is_ok(), "Expected Ok for input: {}", $input);
                    } else {
                        assert!(result.is_err(), "Expected Err for input: {}", $input);
                    }
                }
            )+
        }
    }

    #[test]
    fn test_parse_multiple_cases() {
        test_parse_cases!(
            "5", true,
            "100", true,
            "0", false,
            "-5", false,
            "abc", false,
            "999", true
        );
    }

    // ========== Test with Helper Functions ==========

    #[test]
    fn test_count_lines_with_helper() {
        let text = create_multiline_text();
        assert_eq!(count_lines(text), 3);
    }

    #[test]
    fn test_longest_word_with_helper() {
        let text = create_multiline_text();
        let word = longest_word(text);
        assert!(word.is_some());
    }

    #[test]
    fn test_parse_with_assert_helper() {
        assert_ok_equals(try_parse_positive_int("123"), 123);
    }

    #[test]
    fn test_parse_with_assert_helper_multiple() {
        assert_ok_equals(try_parse_positive_int("1"), 1);
        assert_ok_equals(try_parse_positive_int("9999"), 9999);
    }

    #[test]
    fn test_greet_success() {
        let greeting = greet("Alice");
        assert_eq!(greeting, "Hello, Alice!");
    }

    #[test]
    fn test_greet_with_special_chars() {
        let greeting = greet("Bob O'Brien");
        assert_eq!(greeting, "Hello, Bob O'Brien!");
    }
}

fn main() {
    println!("String Utilities - Solution 02");
    println!("===============================\n");

    let text = "The quick brown fox jumps over the lazy dog";
    println!("Text: {}", text);
    println!("Line count: {}", string_utils::count_lines(text));
    println!("Longest word: {:?}", string_utils::longest_word(text));

    match string_utils::try_parse_positive_int("42") {
        Ok(n) => println!("Parsed: {}", n),
        Err(e) => println!("Error: {}", e),
    }

    let greeting = string_utils::greet("World");
    println!("{}", greeting);

    println!("\nRun tests with: rustc --test s02_test_patterns.rs && ./s02_test_patterns");
}
