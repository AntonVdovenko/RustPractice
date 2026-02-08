/*
    SOLUTION 01: Variables and Mutability

    This is the corrected version. Key fixes:
    1. Added mut keyword to allow reassignment
    2. Changed string literal to integer
    3. Type annotations where needed
    4. Proper variable shadowing
*/

fn main() {
    // FIXED: Added mut to allow reassignment
    let mut x = 5;
    x = 6;
    println!("x = {}", x);  // Output: 6

    // FIXED: Already correct, but shows mut for modifications
    let mut y = 10;
    y = y + 5;
    println!("y = {}", y);  // Output: 15

    // FIXED: Changed "42" (string) to 42 (integer)
    let count: i32 = 42;
    println!("count = {}", count);  // Output: 42

    // FIXED: Shadowing works - creates new binding
    let number = 100;
    let number = number + 50;
    println!("number = {}", number);  // Output: 150

    // FIXED: Type annotation not strictly needed (inferred as i32)
    // but showing explicit annotation is valid
    let temperature: i32 = -5;
    if temperature < 0 {
        println!("It's cold!");  // This will print
    }
    println!("temperature = {}", temperature);  // Output: -5
}
