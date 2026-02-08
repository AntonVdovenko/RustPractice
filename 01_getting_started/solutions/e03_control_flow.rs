/*
    SOLUTION 03: Control Flow - if/else, match, loops

    Demonstrates various control flow patterns in Rust.
*/

fn main() {
    // Test function 1: absolute_value
    println!("abs(-5) = {}", absolute_value(-5));    // Output: 5
    println!("abs(10) = {}", absolute_value(10));    // Output: 10

    // Test function 2: grade_letter
    println!("Grade for 92: {}", grade_letter(92));  // Output: A
    println!("Grade for 75: {}", grade_letter(75));  // Output: C
    println!("Grade for 50: {}", grade_letter(50));  // Output: F

    // Test function 3: sum_to_n
    println!("Sum to 5: {}", sum_to_n(5));           // Output: 15
    println!("Sum to 10: {}", sum_to_n(10));         // Output: 55

    // Test function 4: count_down
    println!("Countdown from 3:");
    count_down(3);                                    // Output: 3 2 1 Blastoff!

    // Test function 5: fizzbuzz_single
    println!("fizzbuzz(3) = {}", fizzbuzz_single(3));      // Output: Fizz
    println!("fizzbuzz(5) = {}", fizzbuzz_single(5));      // Output: Buzz
    println!("fizzbuzz(15) = {}", fizzbuzz_single(15));    // Output: FizzBuzz
    println!("fizzbuzz(7) = {}", fizzbuzz_single(7));      // Output: 7
}

// Function 1: Absolute value using if/else
fn absolute_value(n: i32) -> i32 {
    if n < 0 {
        -n
    } else {
        n
    }
}

// Function 2: Grade letter using if/else if/else
fn grade_letter(score: u32) -> char {
    if score >= 90 {
        'A'
    } else if score >= 80 {
        'B'
    } else if score >= 70 {
        'C'
    } else if score >= 60 {
        'D'
    } else {
        'F'
    }
}

// Function 3: Sum to n using a for loop
fn sum_to_n(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum
}

// Function 4: Count down using a loop
fn count_down(n: u32) {
    for i in (1..=n).rev() {
        print!("{} ", i);
    }
    println!("Blastoff!");
}

// Function 5: FizzBuzz for a single number using if/else
fn fizzbuzz_single(n: u32) -> String {
    if n % 15 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        format!("{}", n)
    }
}
