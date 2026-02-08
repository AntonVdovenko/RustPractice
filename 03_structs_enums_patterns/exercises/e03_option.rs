// Exercise 03: Option<T>
//
// In this exercise, you'll practice:
// - Using Option<T> for optional values
// - Pattern matching with Option
// - Common Option methods: unwrap, unwrap_or, map, and_then
// - Handling missing values safely
//
// Key insight: Option<T> makes "no value" explicit in the type system.
// The compiler forces you to handle both Some(T) and None cases.

// TODO 1: Implement a function that finds a user by name in a vector
// Should return Option<User>
// Return Some(&user) if found, None otherwise

#[derive(Debug, Clone, PartialEq)]
struct User {
    id: u32,
    name: String,
    email: String,
}

fn find_user<'a>(users: &'a [User], name: &str) -> Option<&'a User> {
    // TODO: Iterate through users and return Some(&user) when found
    // Remember to return the reference, not move the value
    todo!()
}

// TODO 2: Implement a function that gets a user by ID
// Should return Option<User> (owned, not a reference)

fn get_user_by_id(users: &[User], id: u32) -> Option<User> {
    // TODO: Find the user and return Some(user.clone()) or None
    // Hint: You'll need to clone because we're returning an owned value
    todo!()
}

// TODO 3: Implement a safe division function
// Should return Option<i32>: Some(quotient) if divisor != 0, None otherwise

fn safe_divide(a: i32, b: i32) -> Option<i32> {
    todo!()
}

// TODO 4: Implement a function that parses a string to an integer safely
// Should return Option<i32>: Some(n) if parse succeeds, None if it fails
// Hint: Use str::parse() which returns Result, or handle the error manually

fn parse_number(s: &str) -> Option<i32> {
    // TODO: Try to parse s as i32
    // You can use:
    // - s.parse::<i32>().ok() to convert Result to Option
    // - Or match on the Result and return Some/None
    todo!()
}

// TODO 5: Implement a function that gets the first and last names
// If the full name contains a space, return Some((first, last))
// Otherwise, return None

fn split_name(full_name: &str) -> Option<(&str, &str)> {
    // TODO: Split by space and return the first and last parts
    // Hint: Use find(' ') to locate the space, or split()
    todo!()
}

// TODO 6: Implement a safe_sqrt function for non-negative numbers
// Should return Option<f64>: Some(sqrt) if number >= 0, None otherwise

fn safe_sqrt(n: f64) -> Option<f64> {
    todo!()
}

// TODO 7: Implement a function that finds the max value in a vector
// Should return Option<i32>: Some(max) if vector is not empty, None otherwise
// Hint: Vec has a max() method? No, but you can use an iterator method

fn find_max(numbers: &[i32]) -> Option<i32> {
    // TODO: Return the maximum value or None if empty
    // Hint: try iter().max()
    todo!()
}

// TODO 8: Implement a chaining example using map and and_then
// Parse a string as a number, double it, and check if it's > 100
// Should return Option<i32>

fn parse_and_check(s: &str) -> Option<i32> {
    // TODO: Use parse_number, then map (double), then filter if > 100
    // Hint: parse_number(s).map(|n| n * 2).and_then(|n| {
    //     if n > 100 { Some(n) } else { None }
    // })
    todo!()
}

fn main() {
    println!("=== Option<T> Tests ===\n");

    // Setup test data
    let users = vec![
        User {
            id: 1,
            name: String::from("Alice"),
            email: String::from("alice@example.com"),
        },
        User {
            id: 2,
            name: String::from("Bob"),
            email: String::from("bob@example.com"),
        },
        User {
            id: 3,
            name: String::from("Charlie"),
            email: String::from("charlie@example.com"),
        },
    ];

    // Test find_user
    println!("--- find_user Tests ---");
    match find_user(&users, "Alice") {
        Some(user) => println!("Found: {:?}", user),
        None => println!("User not found"),
    }

    match find_user(&users, "Dave") {
        Some(user) => println!("Found: {:?}", user),
        None => println!("Dave not found"),
    }

    // Test get_user_by_id
    println!("\n--- get_user_by_id Tests ---");
    if let Some(user) = get_user_by_id(&users, 2) {
        println!("User ID 2: {}", user.name);
    }

    if let Some(user) = get_user_by_id(&users, 99) {
        println!("User ID 99: {}", user.name);
    } else {
        println!("User ID 99 not found");
    }

    // Test safe_divide
    println!("\n--- safe_divide Tests ---");
    match safe_divide(10, 2) {
        Some(result) => println!("10 / 2 = {}", result), // Should be 5
        None => println!("Cannot divide"),
    }

    match safe_divide(10, 0) {
        Some(result) => println!("10 / 0 = {}", result),
        None => println!("Cannot divide by zero"),
    }

    // Using unwrap_or for safe_divide
    let result = safe_divide(20, 4).unwrap_or(0);
    println!("20 / 4 or 0: {}", result); // Should be 5

    // Test parse_number
    println!("\n--- parse_number Tests ---");
    match parse_number("42") {
        Some(n) => println!("Parsed: {}", n),
        None => println!("Parse failed"),
    }

    match parse_number("not_a_number") {
        Some(n) => println!("Parsed: {}", n),
        None => println!("Parse failed"),
    }

    // Test split_name
    println!("\n--- split_name Tests ---");
    if let Some((first, last)) = split_name("Alice Smith") {
        println!("First: {}, Last: {}", first, last);
    }

    if let Some((first, last)) = split_name("Madonna") {
        println!("First: {}, Last: {}", first, last);
    } else {
        println!("Could not split single name");
    }

    // Test safe_sqrt
    println!("\n--- safe_sqrt Tests ---");
    match safe_sqrt(16.0) {
        Some(root) => println!("sqrt(16) = {}", root), // Should be 4.0
        None => println!("Cannot take sqrt of negative"),
    }

    match safe_sqrt(-4.0) {
        Some(root) => println!("sqrt(-4) = {}", root),
        None => println!("Cannot take sqrt of negative number"),
    }

    // Test find_max
    println!("\n--- find_max Tests ---");
    let numbers = vec![3, 1, 4, 1, 5, 9, 2, 6];
    match find_max(&numbers) {
        Some(max) => println!("Max of {:?} is {}", numbers, max), // Should be 9
        None => println!("Empty vector"),
    }

    let empty: Vec<i32> = vec![];
    match find_max(&empty) {
        Some(max) => println!("Max is {}", max),
        None => println!("Empty vector has no max"),
    }

    // Test parse_and_check
    println!("\n--- parse_and_check Tests ---");
    match parse_and_check("30") {
        Some(n) => println!("30 * 2 = {} (passes > 100)", n),
        None => println!("30 * 2 = 60 (fails > 100)"),
    }

    match parse_and_check("60") {
        Some(n) => println!("60 * 2 = {} (passes > 100)", n),
        None => println!("60 * 2 = 120 (fails > 100)"),
    }

    // More chain examples with map
    println!("\n--- Chaining Examples ---");
    let opt = Some(5);
    let doubled = opt.map(|x| x * 2);
    println!("Some(5) mapped (* 2): {:?}", doubled); // Some(10)

    let none: Option<i32> = None;
    let mapped = none.map(|x| x * 2);
    println!("None mapped (* 2): {:?}", mapped); // None
}

// Bonus Challenge (optional):
// 1. Implement a function get_email(users, name) that chains find_user and returns the email
// 2. Create a function process_user(name) that finds the user, parses a number from their ID, and doubles it
// 3. Implement a method to find the user with the longest name from a vector
// 4. Create a "Result<T, E>" version of some functions (for next module!)
