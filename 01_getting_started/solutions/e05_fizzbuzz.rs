/*
    SOLUTION 05: FizzBuzz

    Complete implementation of the classic FizzBuzz problem in Rust.
    Demonstrates loops, conditionals, and string operations.
*/

fn main() {
    // Run fizzbuzz for 15 (classic example)
    fizzbuzz(15);

    println!();  // Blank line

    // Try with 20
    fizzbuzz(20);
}

// Main fizzbuzz function
fn fizzbuzz(n: u32) {
    for i in 1..=n {
        println!("{}", fizzbuzz_value(i));
    }
}

// Helper function to get fizzbuzz value for a single number
fn fizzbuzz_value(num: u32) -> String {
    if num % 15 == 0 {
        // Must check 15 first (divisible by both 3 and 5)
        String::from("FizzBuzz")
    } else if num % 3 == 0 {
        String::from("Fizz")
    } else if num % 5 == 0 {
        String::from("Buzz")
    } else {
        // Convert number to string
        format!("{}", num)
    }
}

/*
    EXTENSION SOLUTION: FizzBuzz with more divisors

    This version handles additional rules:
    - Divisible by 7: "Bazz"
    - Divisible by 11: "Wazz"

    Note: Order matters! Check combinations first.
*/

#[allow(dead_code)]
fn fizzbuzz_extended(n: u32) {
    for i in 1..=n {
        println!("{}", fizzbuzz_value_extended(i));
    }
}

#[allow(dead_code)]
fn fizzbuzz_value_extended(num: u32) -> String {
    let mut result = String::new();

    if num % 3 == 0 {
        result.push_str("Fizz");
    }
    if num % 5 == 0 {
        result.push_str("Buzz");
    }
    if num % 7 == 0 {
        result.push_str("Bazz");
    }
    if num % 11 == 0 {
        result.push_str("Wazz");
    }

    if result.is_empty() {
        format!("{}", num)
    } else {
        result
    }
}

/*
    EXTENSION SOLUTION: FizzBuzz Summary

    Returns a summary of counts instead of printing each value.
*/

#[allow(dead_code)]
fn fizzbuzz_summary(n: u32) -> String {
    let mut fizz_count = 0;
    let mut buzz_count = 0;
    let mut fizzbuzz_count = 0;
    let mut other_count = 0;

    for i in 1..=n {
        if i % 15 == 0 {
            fizzbuzz_count += 1;
        } else if i % 3 == 0 {
            fizz_count += 1;
        } else if i % 5 == 0 {
            buzz_count += 1;
        } else {
            other_count += 1;
        }
    }

    format!(
        "Total: {}, Fizz: {}, Buzz: {}, FizzBuzz: {}, Other: {}",
        n, fizz_count, buzz_count, fizzbuzz_count, other_count
    )
}
