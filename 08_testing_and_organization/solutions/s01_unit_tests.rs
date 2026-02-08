// Solution 01: Unit Tests
// Complete implementation with comprehensive tests

pub mod calculator {
    /// Adds two integers.
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    /// Subtracts b from a.
    pub fn subtract(a: i32, b: i32) -> i32 {
        a - b
    }

    /// Multiplies two integers.
    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    /// Divides a by b. Returns error if b is zero.
    pub fn divide(a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0 {
            Err("Division by zero".to_string())
        } else {
            Ok(a / b)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // ========== Tests for add function ==========

        #[test]
        fn test_add_positive_numbers() {
            assert_eq!(add(2, 3), 5);
            assert_eq!(add(10, 20), 30);
        }

        #[test]
        fn test_add_negative_numbers() {
            assert_eq!(add(-5, -3), -8);
            assert_eq!(add(-1, 1), 0);
        }

        #[test]
        fn test_add_with_zero() {
            assert_eq!(add(0, 0), 0);
            assert_eq!(add(5, 0), 5);
            assert_eq!(add(0, -3), -3);
        }

        #[test]
        fn test_add_large_numbers() {
            assert_eq!(add(1000000, 2000000), 3000000);
        }

        // ========== Tests for subtract function ==========

        #[test]
        fn test_subtract_basic() {
            assert_eq!(subtract(5, 3), 2);
            assert_eq!(subtract(10, 1), 9);
        }

        #[test]
        fn test_subtract_to_negative() {
            assert_eq!(subtract(3, 5), -2);
            assert_eq!(subtract(0, 10), -10);
        }

        #[test]
        fn test_subtract_negative_numbers() {
            assert_eq!(subtract(-5, -3), -2);
            assert_eq!(subtract(-1, 1), -2);
        }

        // ========== Tests for multiply function ==========

        #[test]
        fn test_multiply_basic() {
            assert_eq!(multiply(3, 4), 12);
            assert_eq!(multiply(5, 5), 25);
        }

        #[test]
        fn test_multiply_by_zero() {
            assert_eq!(multiply(5, 0), 0);
            assert_eq!(multiply(0, 0), 0);
        }

        #[test]
        fn test_multiply_negative_numbers() {
            assert_eq!(multiply(-3, 4), -12);
            assert_eq!(multiply(-2, -3), 6);
        }

        // ========== Tests for divide function ==========

        #[test]
        fn test_divide_success() {
            assert_eq!(divide(10.0, 2.0), Ok(5.0));
            assert_eq!(divide(7.0, 2.0), Ok(3.5));
        }

        #[test]
        fn test_divide_by_zero() {
            assert_eq!(divide(10.0, 0.0), Err("Division by zero".to_string()));
        }

        #[test]
        fn test_divide_negative_result() {
            assert_eq!(divide(-10.0, 2.0), Ok(-5.0));
            assert_eq!(divide(10.0, -2.0), Ok(-5.0));
        }

        #[test]
        fn test_divide_returns_float() {
            let result = divide(1.0, 3.0).unwrap();
            assert!((result - 0.333333).abs() < 0.0001);
        }

        #[test]
        fn test_divide_zero_numerator() {
            assert_eq!(divide(0.0, 5.0), Ok(0.0));
        }
    }
}

fn main() {
    println!("Calculator Library - Solution 01");
    println!("==================================\n");

    println!("Addition: 5 + 3 = {}", calculator::add(5, 3));
    println!("Subtraction: 5 - 3 = {}", calculator::subtract(5, 3));
    println!("Multiplication: 5 * 3 = {}", calculator::multiply(5, 3));

    match calculator::divide(10.0, 2.0) {
        Ok(result) => println!("Division: 10 / 2 = {}", result),
        Err(e) => println!("Division error: {}", e),
    }

    match calculator::divide(10.0, 0.0) {
        Ok(result) => println!("Division: 10 / 0 = {}", result),
        Err(e) => println!("Division error: {}", e),
    }

    println!("\nRun tests with: rustc --test s01_unit_tests.rs && ./s01_unit_tests");
}
