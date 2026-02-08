// Exercise 04: String vs &str
//
// Master the distinction between String and &str:
// - String: owns heap-allocated data
// - &str: borrows a string slice
// - Conversions between them
// - When to use each

// EXERCISE 1: String Creation
fn exercise_1() {
    // Create String from literal using String::from
    let s1 = String::from("hello");
    println!("s1: {}", s1);

    // Create String from literal using .to_string()
    let s2 = "world".to_string();
    println!("s2: {}", s2);

    // String literal is &str
    let s3 = "rust";  // Type: &'static str
    println!("s3: {}", s3);

    // What's the difference in memory between s1, s2, and s3?
}

// EXERCISE 2: String to &str Conversion
fn exercise_2() {
    let s = String::from("hello");

    // Convert String to &str
    let r: &str = &s;
    println!("r: {}", r);

    // Or use as_str()
    let r2 = s.as_str();
    println!("r2: {}", r2);

    // s is still owned by us
    println!("s: {}", s);
}

// EXERCISE 3: &str to String Conversion
fn exercise_3() {
    let r = "hello";  // &str

    // Convert &str to String
    let s = r.to_string();
    println!("s: {}", s);

    // Or using String::from
    let s2 = String::from(r);
    println!("s2: {}", s2);

    // r is still valid (&str is not consumed)
    println!("r: {}", r);
}

// EXERCISE 4: Function Flexibility with &str
fn exercise_4() {
    let owned = String::from("hello");
    let borrowed = "world";
    let sliced = &owned[..5];

    // All should work with functions accepting &str
    print_message(owned);      // ERROR: String -> need &String first
    print_message(borrowed);   // OK: &str directly
    print_message(sliced);     // OK: &str from slice
}

fn print_message(msg: &str) {  // Use &str for flexibility
    println!("Message: {}", msg);
}

// EXERCISE 5: Function Parameters
fn exercise_5() {
    let s = String::from("rust");

    // Bad practice: takes ownership
    // takes_string_ownership(s);
    // println!("{}", s);  // ERROR: s was moved

    // Good practice: borrows
    borrows_string(&s);
    println!("{}", s);  // s still valid
}

fn takes_string_ownership(s: String) {
    println!("Owned: {}", s);
}

fn borrows_string(s: &str) {
    println!("Borrowed: {}", s);
}

// EXERCISE 6: String Concatenation
fn exercise_6() {
    let s1 = String::from("hello");
    let s2 = String::from("world");

    // Using +
    let s3 = s1 + " " + &s2;  // Note the &s2!
    println!("s3: {}", s3);

    // Is s1 still valid?
    // println!("s1: {}", s1);  // What happens?

    // Better approach: format!
    let s1 = String::from("hello");
    let s2 = String::from("world");
    let s3 = format!("{} {}", s1, s2);
    println!("s3: {}", s3);
    println!("s1: {}", s1);  // Both still valid!
    println!("s2: {}", s2);
}

// EXERCISE 7: Building Strings
fn exercise_7() {
    let mut s = String::new();

    // Add characters
    s.push('h');
    s.push('i');
    println!("s: {}", s);

    // Add string slices
    s.push_str("!");
    s.push_str(" This is ");
    println!("s: {}", s);

    // Add owned String
    let more = String::from("rust");
    s.push_str(&more);  // Need &more
    println!("s: {}", s);
}

// EXERCISE 8: String Methods
fn exercise_8() {
    let s = String::from("  hello world  ");

    // Trimming
    println!("trimmed: '{}'", s.trim());

    // Case conversion
    println!("uppercase: {}", s.to_uppercase());
    println!("lowercase: {}", s.to_lowercase());

    // Iteration
    for c in s.chars() {
        print!("{} ", c);
    }
    println!();

    // Search
    if let Some(pos) = s.find("world") {
        println!("found 'world' at position {}", pos);
    }

    // Replace
    let replaced = s.replace("world", "rust");
    println!("replaced: {}", replaced);

    // s is still valid
    println!("s: {}", s);
}

// EXERCISE 9: Slicing Strings
fn exercise_9() {
    let s = String::from("hello");

    // Slice the string
    let slice = &s[0..3];
    println!("slice: {}", slice);

    // &s[0..3] is a &str, not a String
    // Type of slice is &str

    // Iterate by bytes
    let bytes = s.as_bytes();
    println!("bytes: {:?}", bytes);

    // Iterate by characters
    for c in s.chars() {
        println!("char: {}", c);
    }
}

// EXERCISE 10: Return Types
fn exercise_10() {
    // Function returning owned String
    let owned = create_string();
    println!("owned: {}", owned);

    // Function returning borrowed &str
    let borrowed = "static string";
    let ref_borrowed = borrow_from_static();
    println!("ref_borrowed: {}", ref_borrowed);

    // Owned is our responsibility to manage
    // Borrowed we don't own
}

fn create_string() -> String {
    String::from("created")
}

fn borrow_from_static() -> &'static str {
    "static"
}

// EXERCISE 11: Common Conversions
fn exercise_11() {
    let s = String::from("hello");

    // To &str
    let r: &str = &s;
    println!("&str: {}", r);

    // To bytes
    let bytes = s.as_bytes();
    println!("bytes: {:?}", bytes);

    // To char vec
    let chars: Vec<char> = s.chars().collect();
    println!("chars: {:?}", chars);

    // Back to String from chars
    let s2: String = chars.iter().collect();
    println!("from chars: {}", s2);

    // Split into parts
    let words: Vec<&str> = s.split(' ').collect();
    println!("words: {:?}", words);
}

// EXERCISE 12: Practical Example - Parse Command
fn exercise_12() {
    // Parse a command like "cmd arg1 arg2"
    let input = "hello world test";

    // Split into parts
    let parts: Vec<&str> = input.split_whitespace().collect();

    if !parts.is_empty() {
        let command = parts[0];
        let args = &parts[1..];

        println!("command: {}", command);
        println!("args: {:?}", args);
    }
}

fn main() {
    println!("Uncomment exercises one at a time and work through them!");
    println!("Start with exercise_1()");

    // Uncomment each exercise to work on it:
    // exercise_1();
    // exercise_2();
    // exercise_3();
    // exercise_4();
    // exercise_5();
    // exercise_6();
    // exercise_7();
    // exercise_8();
    // exercise_9();
    // exercise_10();
    // exercise_11();
    // exercise_12();
}
