/*
    EXERCISE 03: Control Flow - if/else, match, loops

    Complete the following functions using control flow constructs.
    Each function demonstrates a different control flow pattern.

    Your goal: Implement each function correctly using the specified control flow.
*/

fn main() {
    // Test function 1: absolute_value
    println!("abs(-5) = {}", absolute_value(-5));    // Expected: 5
    println!("abs(10) = {}", absolute_value(10));    // Expected: 10

    // Test function 2: grade_letter
    println!("Grade for 92: {}", grade_letter(92));  // Expected: 'A'
    println!("Grade for 75: {}", grade_letter(75));  // Expected: 'C'
    println!("Grade for 50: {}", grade_letter(50));  // Expected: 'F'

    // Test function 3: sum_to_n
    println!("Sum to 5: {}", sum_to_n(5));           // Expected: 15 (1+2+3+4+5)
    println!("Sum to 10: {}", sum_to_n(10));         // Expected: 55

    // Test function 4: count_down
    println!("Countdown from 3:");
    count_down(3);                                    // Prints: 3, 2, 1, Blastoff!

    // Test function 5: fizzbuzz_single
    println!("fizzbuzz(3) = {}", fizzbuzz_single(3));      // Expected: "Fizz"
    println!("fizzbuzz(5) = {}", fizzbuzz_single(5));      // Expected: "Buzz"
    println!("fizzbuzz(15) = {}", fizzbuzz_single(15));    // Expected: "FizzBuzz"
    println!("fizzbuzz(7) = {}", fizzbuzz_single(7));      // Expected: "7"
}

// TODO 1: Implement using if/else
// Return the absolute value of a number
// Hint: if n < 0 { -n } else { n }
fn absolute_value(n: i32) -> i32 {
    // TODO: Implement this
    0
}

// TODO 2: Implement using if/else if/else
// Return the letter grade for a percentage score
// A: 90-100, B: 80-89, C: 70-79, D: 60-69, F: 0-59
fn grade_letter(score: u32) -> char {
    // TODO: Implement this
    'F'
}

// TODO 3: Implement using a loop (while or for)
// Return the sum of all numbers from 1 to n
// For n=5: 1+2+3+4+5 = 15
fn sum_to_n(n: u32) -> u32 {
    // TODO: Implement this
    0
}

// TODO 4: Implement using a loop
// Print numbers from n down to 1, then print "Blastoff!"
// Does NOT return a value
fn count_down(n: u32) {
    // TODO: Implement this
}

// TODO 5: Implement using if/else or match
// Classic FizzBuzz logic for a single number:
// - If divisible by both 3 and 5: return "FizzBuzz"
// - If divisible by 3: return "Fizz"
// - If divisible by 5: return "Buzz"
// - Otherwise: return the number as a String
// Hint: Use format!("{}", n) to convert number to String
fn fizzbuzz_single(n: u32) -> String {
    // TODO: Implement this
    String::new()
}
