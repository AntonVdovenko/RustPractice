// Solution 01: Closures
//
// Complete solutions demonstrating closure concepts and usage.

fn exercise_1_captured_variable() {
    let multiplier = 5;
    let multiply = |x| x * multiplier;

    assert_eq!(multiply(3), 15);
    assert_eq!(multiply(10), 50);
    println!("✓ Exercise 1: Closure capturing variable");
}

fn exercise_2_fnmut_closure() {
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        counter
    };

    assert_eq!(increment(), 1);
    assert_eq!(increment(), 2);
    assert_eq!(increment(), 3);
    println!("✓ Exercise 2: FnMut closure modifying state");
}

fn exercise_3_fnonce_closure() {
    let s = String::from("hello");
    let consume_string = || s.len();

    assert_eq!(consume_string(), 5);
    println!("✓ Exercise 3: FnOnce closure consuming value");
}

fn exercise_4_move_keyword() {
    let value = 42;
    let create_vec = move || vec![value, value, value];

    let result = create_vec();
    assert_eq!(result, vec![42, 42, 42]);
    println!("✓ Exercise 4: move keyword forcing ownership transfer");
}

fn apply_operation<F>(a: i32, b: i32, operation: F) -> i32
where
    F: Fn(i32, i32) -> i32,
{
    operation(a, b)
}

fn exercise_5_closure_parameter() {
    let add_result = apply_operation(5, 3, |a, b| a + b);
    let mul_result = apply_operation(5, 3, |a, b| a * b);
    let pow_result = apply_operation(2, 3, |a, b| a.pow(b as u32));

    assert_eq!(add_result, 8);
    assert_eq!(mul_result, 15);
    assert_eq!(pow_result, 8);
    println!("✓ Exercise 5: Passing closures as parameters");
}

fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

fn exercise_6_returning_closure() {
    let times_three = make_multiplier(3);
    let times_ten = make_multiplier(10);

    assert_eq!(times_three(5), 15);
    assert_eq!(times_ten(5), 50);
    println!("✓ Exercise 6: Returning closures from functions");
}

fn process_with_callbacks<F, G>(value: i32, on_success: F, on_error: G)
where
    F: Fn(i32) -> String,
    G: Fn(&str) -> String,
{
    if value > 0 {
        println!("Success: {}", on_success(value));
    } else {
        println!("Error: {}", on_error("Value must be positive"));
    }
}

fn exercise_7_callback_closures() {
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

fn exercise_8_closure_with_iteration() {
    let numbers = vec![1, 2, 3, 4, 5];

    let squared: Vec<_> = numbers.iter().map(|&x| x * x).collect();
    assert_eq!(squared, vec![1, 4, 9, 16, 25]);

    let evens: Vec<_> = numbers.iter().filter(|&&x| x % 2 == 0).copied().collect();
    assert_eq!(evens, vec![2, 4]);

    println!("✓ Exercise 8: Closures with iteration methods");
}

fn exercise_9_capture_mode_inference() {
    let x = 10;
    let mut y = 20;
    let s = "hello";

    let read_x = || x * 2;
    let mut modify_y = || {
        y += 5;
        y
    };
    let read_s = || s.len();

    assert_eq!(read_x(), 20);
    assert_eq!(modify_y(), 25);
    assert_eq!(read_s(), 5);

    println!("✓ Exercise 9: Capture mode inference");
}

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

    let young_names: Vec<String> = people
        .iter()
        .filter(|p| p.age > 26)
        .map(|p| p.name.clone())
        .collect();

    assert_eq!(young_names, vec!["Bob", "Charlie"]);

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
    println!("=== Closures Solutions ===\n");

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

    println!("\n✓ All closure solutions completed!");
}
