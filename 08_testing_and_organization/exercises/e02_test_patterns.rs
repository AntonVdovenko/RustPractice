// Exercise 02: Advanced Test Patterns
// ====================================
// Learn different testing techniques: edge cases, should_panic, Result-returning tests,
// test helpers, and parameterized-style tests.
//
// TODO:
// 1. Implement functions that need different testing approaches
// 2. Write tests with #[should_panic] for functions that panic
// 3. Write Result-returning tests for better error handling
// 4. Create test helpers for setup/teardown
// 5. Use parameterized-style tests with macros
//
// Run with: rustc --test e02_test_patterns.rs && ./e02_test_patterns
// Or: cargo test --lib (in a Cargo project)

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

    // TODO: Test count_lines
    // - test_count_lines_single_line
    // - test_count_lines_multiple_lines
    // - test_count_lines_with_empty_lines (should skip empty lines)
    // - test_count_lines_only_whitespace

    // TODO: Test longest_word
    // - test_longest_word_single_word
    // - test_longest_word_multiple_words
    // - test_longest_word_empty_string (should be None)
    // - test_longest_word_equal_lengths (any longest word is ok)

    // ========== Tests with #[should_panic] ==========

    // TODO: Add tests with #[should_panic]
    // - test_parse_positive_int_negative_panics
    //   Use: #[test]
    //        #[should_panic]
    // - test_parse_positive_int_invalid_panics
    // - test_greet_empty_name_panics
    // - test_parse_positive_int_specific_panic_message
    //   Use: #[test]
    //        #[should_panic(expected = "must be positive")]

    // ========== Result-Returning Tests ==========

    // TODO: Write Result-returning tests for try_parse_positive_int
    // These allow use of ? operator for cleaner error handling
    // Example:
    // #[test]
    // fn test_try_parse_success() -> Result<(), String> {
    //     let result = try_parse_positive_int("42")?;
    //     assert_eq!(result, 42);
    //     Ok(())
    // }

    // Test cases to cover:
    // - test_try_parse_valid_positive
    // - test_try_parse_zero_returns_error
    // - test_try_parse_negative_returns_error
    // - test_try_parse_invalid_string_returns_error

    // ========== Parameterized-Style Tests ==========

    // Create a macro to test multiple similar cases
    // Note: Rust doesn't have built-in parameterized tests like pytest,
    // but we can use macros!

    // TODO: Uncomment and complete this test macro pattern
    /*
    macro_rules! test_parse_cases {
        ($($input:expr, $expected:expr),+) => {
            $(
                {
                    let result = try_parse_positive_int($input);
                    if $expected.is_ok() {
                        assert_eq!(result, $expected);
                    } else {
                        assert!(result.is_err());
                    }
                }
            )+
        }
    }

    #[test]
    fn test_parse_multiple_cases() {
        // Test cases: (input, expected_result)
        // You can test: "5", "100", "0", "-5", "abc"
        // test_parse_cases!(
        //     "5", Ok(5),
        //     "100", Ok(100),
        //     "0", Err(...),
        //     "-5", Err(...)
        // );
    }
    */

    // ========== Test with Helper Functions ==========

    // TODO: Test using the helper functions
    // - test_count_lines_with_helper (use create_multiline_text)
    // - test_longest_word_with_helper (pass create_multiline_text to longest_word)
    // - test_parse_with_assert_helper (use assert_ok_equals)
}

fn main() {
    println!("This is a test module. Run with: rustc --test e02_test_patterns.rs");
}
