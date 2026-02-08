// Solution 03: Option<T>
//
// Demonstrates safe handling of optional values using Option<T>,
// pattern matching, and common Option methods.

#[derive(Debug, Clone, PartialEq)]
struct User {
    id: u32,
    name: String,
    email: String,
}

fn find_user<'a>(users: &'a [User], name: &str) -> Option<&'a User> {
    for user in users {
        if user.name == name {
            return Some(user);
        }
    }
    None
}

fn get_user_by_id(users: &[User], id: u32) -> Option<User> {
    for user in users {
        if user.id == id {
            return Some(user.clone());
        }
    }
    None
}

fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn parse_number(s: &str) -> Option<i32> {
    s.parse::<i32>().ok()
}

fn split_name(full_name: &str) -> Option<(&str, &str)> {
    match full_name.find(' ') {
        Some(index) => {
            let (first, rest) = full_name.split_at(index);
            let last = &rest[1..]; // Skip the space
            Some((first, last))
        }
        None => None,
    }
}

fn safe_sqrt(n: f64) -> Option<f64> {
    if n >= 0.0 {
        Some(n.sqrt())
    } else {
        None
    }
}

fn find_max(numbers: &[i32]) -> Option<i32> {
    numbers.iter().max().copied()
}

fn parse_and_check(s: &str) -> Option<i32> {
    parse_number(s).map(|n| n * 2).and_then(|n| {
        if n > 100 {
            Some(n)
        } else {
            None
        }
    })
}

fn main() {
    println!("=== Option<T> Tests ===\n");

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

    println!("--- find_user Tests ---");
    match find_user(&users, "Alice") {
        Some(user) => println!("Found: {:?}", user),
        None => println!("User not found"),
    }

    match find_user(&users, "Dave") {
        Some(user) => println!("Found: {:?}", user),
        None => println!("Dave not found"),
    }

    println!("\n--- get_user_by_id Tests ---");
    if let Some(user) = get_user_by_id(&users, 2) {
        println!("User ID 2: {}", user.name);
    }

    if let Some(user) = get_user_by_id(&users, 99) {
        println!("User ID 99: {}", user.name);
    } else {
        println!("User ID 99 not found");
    }

    println!("\n--- safe_divide Tests ---");
    match safe_divide(10, 2) {
        Some(result) => println!("10 / 2 = {}", result),
        None => println!("Cannot divide"),
    }

    match safe_divide(10, 0) {
        Some(result) => println!("10 / 0 = {}", result),
        None => println!("Cannot divide by zero"),
    }

    let result = safe_divide(20, 4).unwrap_or(0);
    println!("20 / 4 or 0: {}", result);

    println!("\n--- parse_number Tests ---");
    match parse_number("42") {
        Some(n) => println!("Parsed: {}", n),
        None => println!("Parse failed"),
    }

    match parse_number("not_a_number") {
        Some(n) => println!("Parsed: {}", n),
        None => println!("Parse failed"),
    }

    println!("\n--- split_name Tests ---");
    if let Some((first, last)) = split_name("Alice Smith") {
        println!("First: {}, Last: {}", first, last);
    }

    if let Some((first, last)) = split_name("Madonna") {
        println!("First: {}, Last: {}", first, last);
    } else {
        println!("Could not split single name");
    }

    println!("\n--- safe_sqrt Tests ---");
    match safe_sqrt(16.0) {
        Some(root) => println!("sqrt(16) = {}", root),
        None => println!("Cannot take sqrt of negative"),
    }

    match safe_sqrt(-4.0) {
        Some(root) => println!("sqrt(-4) = {}", root),
        None => println!("Cannot take sqrt of negative number"),
    }

    println!("\n--- find_max Tests ---");
    let numbers = vec![3, 1, 4, 1, 5, 9, 2, 6];
    match find_max(&numbers) {
        Some(max) => println!("Max of {:?} is {}", numbers, max),
        None => println!("Empty vector"),
    }

    let empty: Vec<i32> = vec![];
    match find_max(&empty) {
        Some(max) => println!("Max is {}", max),
        None => println!("Empty vector has no max"),
    }

    println!("\n--- parse_and_check Tests ---");
    match parse_and_check("30") {
        Some(n) => println!("30 * 2 = {} (passes > 100)", n),
        None => println!("30 * 2 = 60 (fails > 100)"),
    }

    match parse_and_check("60") {
        Some(n) => println!("60 * 2 = {} (passes > 100)", n),
        None => println!("60 * 2 = 120 (fails > 100)"),
    }

    println!("\n--- Chaining Examples ---");
    let opt = Some(5);
    let doubled = opt.map(|x| x * 2);
    println!("Some(5) mapped (* 2): {:?}", doubled);

    let none: Option<i32> = None;
    let mapped = none.map(|x| x * 2);
    println!("None mapped (* 2): {:?}", mapped);
}
