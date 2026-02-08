// Exercise 01: Unit Tests
// ========================
// Write a calculator module with functions and comprehensive tests.
//
// TODO:
// 1. Implement add, subtract, multiply functions (return i32)
// 2. Implement divide function (return Result<f64, String>)
// 3. Write unit tests for success cases
// 4. Write unit tests for error cases (especially divide by zero)
// 5. Test edge cases (negative numbers, zero, large numbers)
//
// Run with: rustc --test e01_unit_tests.rs && ./e01_unit_tests
// Or in a Cargo project: cargo test --lib

pub mod calculator {
    /// Adds two integers.
    pub fn add(a: i32, b: i32) -> i32 {
        // TODO: Implement
        todo!()
    }

    /// Subtracts b from a.
    pub fn subtract(a: i32, b: i32) -> i32 {
        // TODO: Implement
        todo!()
    }

    /// Multiplies two integers.
    pub fn multiply(a: i32, b: i32) -> i32 {
        // TODO: Implement
        todo!()
    }

    /// Divides a by b. Returns error if b is zero.
    pub fn divide(a: f64, b: f64) -> Result<f64, String> {
        // TODO: Implement
        // Should return Err("Division by zero") if b == 0.0
        todo!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // TODO: Write tests for add function
        // - test_add_positive_numbers
        // - test_add_negative_numbers
        // - test_add_with_zero
        // - test_add_large_numbers

        // TODO: Write tests for subtract function
        // - test_subtract_basic
        // - test_subtract_to_negative
        // - test_subtract_negative_numbers

        // TODO: Write tests for multiply function
        // - test_multiply_basic
        // - test_multiply_by_zero
        // - test_multiply_negative_numbers

        // TODO: Write tests for divide function
        // - test_divide_success
        // - test_divide_by_zero (should be Err)
        // - test_divide_negative_result
        // - test_divide_returns_float

        // Hint: Use assert_eq!, assert_ne!, assert!
        // For Result types:
        // - Use assert!(result.is_ok()) or assert!(result.is_err())
        // - Use assert_eq!(result, Ok(expected_value))
        // - Use assert_eq!(result, Err(expected_error))
    }
}

fn main() {
    println!("This is a test module. Run with: rustc --test e01_unit_tests.rs");
}
