/*
    EXERCISE 01: Variables and Mutability

    Fix the following code. There are 5 errors related to:
    1. Immutable variable reassignment
    2. Type mismatches
    3. Missing mut keyword
    4. Variable shadowing
    5. Incorrect type annotation

    Your goal: Make this code compile without errors.

    HINT: Read the compiler errors carefully! They tell you exactly what's wrong.
*/

fn main() {
    // TODO 1: Fix - cannot assign twice to immutable variable `x`
    let x = 5;
    x = 6;
    println!("x = {}", x);

    // TODO 2: Fix - mutable variable needs mut keyword
    let mut y = 10;
    y = y + 5;
    println!("y = {}", y);

    // TODO 3: Fix - type mismatch: expected i32, found &str
    let count: i32 = "42";
    println!("count = {}", count);

    // TODO 4: Fix - use this to test shadowing
    let number = 100;
    let number = number + 50;  // This should work - you just need to fix the others
    println!("number = {}", number);

    // TODO 5: Fix - explicit type annotation required here
    let temperature = -5;
    if temperature < 0 {
        println!("It's cold!");
    }
    println!("temperature = {}", temperature);
}
