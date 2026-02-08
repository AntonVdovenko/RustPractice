// Exercise 01: Closures
//
// Practice writing and using closures in various scenarios:
// 1. Closures that capture variables from enclosing scope
// 2. Passing closures as function parameters
// 3. Returning closures from functions
// 4. Understanding capture modes: Fn, FnMut, FnOnce
//
// Instructions: Fill in the TODO sections to make the program compile and pass the assertions.

// Exercise 1: Basic closure with captured variable
fn exercise_1_captured_variable() {
    // TODO: Create a closure that captures 'multiplier' from the outer scope
    // and returns the product of its parameter and multiplier
    let multiplier = 5;
    let multiply = |x| x * multiplier;

    // Test
    assert_eq!(multiply(3), 15);
    assert_eq!(multiply(10), 50);
    println!("✓ Exercise 1: Closure capturing variable");
}

// Exercise 2: Closure that modifies captured state (FnMut)
fn exercise_2_fnmut_closure() {
    // TODO: Create a closure that takes ownership of 'counter' and increments it
    // The closure should be mutable and modifiable captured variables
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        counter
    };

    // Test
    assert_eq!(increment(), 1);
    assert_eq!(increment(), 2);
    assert_eq!(increment(), 3);
    println!("✓ Exercise 2: FnMut closure modifying state");
}

// Exercise 3: Closure that consumes a value (FnOnce)
fn exercise_3_fnonce_closure() {
    // TODO: Create a closure that takes ownership of a String
    // and returns its length. This closure should consume the String.
    let s = String::from("hello");
    let consume_string = || s.len();

    // Test
    assert_eq!(consume_string(), 5);
    // Note: After calling the closure, s is no longer accessible
    // if the closure truly consumed it. Try uncommenting the line below:
    // assert_eq!(s.len(), 5);  // This should fail to compile
    println!("✓ Exercise 3: FnOnce closure consuming value");
}

// Exercise 4: Using 'move' keyword to force ownership
fn exercise_4_move_keyword() {
    // TODO: Create a closure with the 'move' keyword that forces it to take
    // ownership of 'value', even though it only reads it.
    // The closure should return a new vector with the value repeated 3 times.
    let value = 42;
    let create_vec = move || vec![value, value, value];

    let result = create_vec();
    assert_eq!(result, vec![42, 42, 42]);
    // Note: 'value' is no longer accessible here because it was moved
    println!("✓ Exercise 4: move keyword forcing ownership transfer");
}

// Exercise 5: Passing a closure as a function parameter
fn apply_operation<F>(a: i32, b: i32, operation: F) -> i32
where
    F: Fn(i32, i32) -> i32,
{
    // TODO: Call the operation closure with a and b as arguments
    operation(a, b)
}

fn exercise_5_closure_parameter() {
    // TODO: Call apply_operation with three different operations:
    // 1. Addition: a + b
    // 2. Multiplication: a * b
    // 3. Power: a^b

    let add_result = apply_operation(5, 3, |a, b| a + b);
    let mul_result = apply_operation(5, 3, |a, b| a * b);
    let pow_result = apply_operation(2, 3, |a, b| a.pow(b as u32));

    assert_eq!(add_result, 8);
    assert_eq!(mul_result, 15);
    assert_eq!(pow_result, 8);
    println!("✓ Exercise 5: Passing closures as parameters");
}

// Exercise 6: Returning a closure from a function
fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    // TODO: Return a closure that multiplies its input by 'factor'
    // Use the 'move' keyword to capture 'factor'
    move |x| x * factor
}

fn exercise_6_returning_closure() {
    let times_three = make_multiplier(3);
    let times_ten = make_multiplier(10);

    assert_eq!(times_three(5), 15);
    assert_eq!(times_ten(5), 50);
    println!("✓ Exercise 6: Returning closures from functions");
}

// Exercise 7: Closure trait bounds - accepting different closure types
fn process_with_callbacks<F, G>(value: i32, on_success: F, on_error: G)
where
    F: Fn(i32) -> String,
    G: Fn(&str) -> String,
{
    if value > 0 {
        // TODO: Call on_success with value and print the result
        println!("Success: {}", on_success(value));
    } else {
        // TODO: Call on_error with an error message and print the result
        println!("Error: {}", on_error("Value must be positive"));
    }
}

fn exercise_7_callback_closures() {
    // TODO: Call process_with_callbacks with:
    // - A success callback that formats the value
    // - An error callback that formats the error message

    process_with_callbacks(
        42,
        |v| format!("Processed value: {}", v),
        |e| format!("Error: {}", e),
    );

    process_with_callbacks(
        -5,
        |v| format!("Processed value: {}", v),
        |e| format!("{}", e),
    );

    println!("✓ Exercise 7: Callbacks with different closure types");
}

// Exercise 8: Combining closures with iteration
fn exercise_8_closure_with_iteration() {
    let numbers = vec![1, 2, 3, 4, 5];

    // TODO: Use a closure with map() to square each number
    let squared: Vec<_> = numbers.iter().map(|&x| x * x).collect();
    assert_eq!(squared, vec![1, 4, 9, 16, 25]);

    // TODO: Use a closure with filter() to keep only even numbers
    let evens: Vec<_> = numbers.iter().filter(|&&x| x % 2 == 0).copied().collect();
    assert_eq!(evens, vec![2, 4]);

    println!("✓ Exercise 8: Closures with iteration methods");
}

// Exercise 9: Understanding capture modes automatically
fn exercise_9_capture_mode_inference() {
    let x = 10;        // Copy type
    let mut y = 20;    // Mutable
    let s = "hello";   // &str (immutable borrow)

    // This closure only reads x: implements Fn
    let read_x = || x * 2;

    // This closure modifies y: implements FnMut
    let mut modify_y = || {
        y += 5;
        y
    };

    // This closure reads s: implements Fn (borrows immutably)
    let read_s = || s.len();

    assert_eq!(read_x(), 20);
    assert_eq!(modify_y(), 25);
    assert_eq!(read_s(), 5);

    println!("✓ Exercise 9: Capture mode inference");
}

// Exercise 10: Complex closure - data transformation
fn exercise_10_complex_closure() {
    #[derive(Debug, Clone)]
    struct Person {
        name: String,
        age: u32,
    }

    let people = vec![
        Person {
            name: "Alice".into(),
            age: 25,
        },
        Person {
            name: "Bob".into(),
            age: 30,
        },
        Person {
            name: "Charlie".into(),
            age: 35,
        },
    ];

    // TODO: Use a closure to filter people older than 26 and map to just their names
    let young_names: Vec<String> = people
        .iter()
        .filter(|p| p.age > 26)
        .map(|p| p.name.clone())
        .collect();

    assert_eq!(young_names, vec!["Bob", "Charlie"]);

    // TODO: Use a fold with a closure to create a comma-separated string of all names
    let all_names = people.iter().fold(String::new(), |acc, p| {
        if acc.is_empty() {
            p.name.clone()
        } else {
            format!("{}, {}", acc, p.name)
        }
    });

    assert_eq!(all_names, "Alice, Bob, Charlie");

    println!("✓ Exercise 10: Complex data transformation with closures");
}

fn main() {
    println!("=== Closures Exercises ===\n");

    exercise_1_captured_variable();
    exercise_2_fnmut_closure();
    exercise_3_fnonce_closure();
    exercise_4_move_keyword();
    exercise_5_closure_parameter();
    exercise_6_returning_closure();
    exercise_7_callback_closures();
    exercise_8_closure_with_iteration();
    exercise_9_capture_mode_inference();
    exercise_10_complex_closure();

    println!("\n✓ All closure exercises completed!");
}
