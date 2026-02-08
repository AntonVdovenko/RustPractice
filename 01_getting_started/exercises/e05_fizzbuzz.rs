/*
    EXERCISE 05: FizzBuzz - Classic Programming Challenge in Rust

    Write a complete FizzBuzz implementation from scratch.
    This exercise combines everything you've learned:
    - Functions with parameters and return types
    - Loops and iteration with ranges
    - if/else and match expressions
    - String operations

    FizzBuzz Rules:
    1. For numbers 1 to n:
    2. If divisible by 3: print "Fizz"
    3. If divisible by 5: print "Buzz"
    4. If divisible by both 3 and 5: print "FizzBuzz"
    5. Otherwise: print the number itself

    Example output for n=15:
    1
    2
    Fizz
    4
    Buzz
    Fizz
    7
    8
    Fizz
    Buzz
    11
    Fizz
    13
    14
    FizzBuzz
*/

fn main() {
    // TODO 1: Call fizzbuzz(15) to print the classic example
    fizzbuzz(15);

    println!();  // Blank line for readability

    // TODO 2: Try with a different number
    fizzbuzz(20);
}

// TODO 3: Implement the fizzbuzz function
// Parameters: n (u32) - the upper limit (inclusive)
// Return type: nothing (the function just prints)
// Body:
//   - Use a for loop with range 1..=n
//   - For each number, call fizzbuzz_value() and print the result
fn fizzbuzz(n: u32) {
    // TODO: Implement this
}

// TODO 4: Implement the fizzbuzz_value helper function
// Parameters: num (u32) - a single number
// Return type: String - the fizzbuzz result for that number
// Logic:
//   - If divisible by both 3 and 5: return "FizzBuzz"
//   - Else if divisible by 3: return "Fizz"
//   - Else if divisible by 5: return "Buzz"
//   - Else: return the number as a string
// Hint: Use format!("{}", num) to convert number to String
fn fizzbuzz_value(num: u32) -> String {
    // TODO: Implement this
    String::new()
}

/*
    EXTENSION CHALLENGES (Optional):

    Once you have the basic version working, try these:

    1. Modify fizzbuzz_value to work with more divisors:
       - Divisible by 7: "Buzz" becomes "Bazz"
       - Divisible by 11: also print "Wazz"
       Example: 77 -> "BazzWazz"

    2. Write a fizzbuzz_summary function that:
       - Takes n (u32)
       - Returns a String with counts like:
         "Total: 15, Fizz: 4, Buzz: 3, FizzBuzz: 1, Other: 7"

    3. Modify fizzbuzz to take a second parameter for the interval:
       fizzbuzz_custom(100, 5) -> only print every 5th fizzbuzz result

    4. Write the output to a String instead of printing:
       fn fizzbuzz_to_string(n: u32) -> String { ... }
*/
