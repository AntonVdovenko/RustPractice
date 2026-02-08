// SOLUTION: Exercise 04 - String vs &str
//
// These solutions demonstrate the String/&str distinction clearly.

// EXERCISE 1: String Creation (SOLUTION)
fn exercise_1() {
    // Create String from literal using String::from
    let s1 = String::from("hello");
    println!("s1: {}", s1);
    println!("s1 type: String (owned, heap-allocated)");

    // Create String from literal using .to_string()
    let s2 = "world".to_string();
    println!("s2: {}", s2);
    println!("s2 type: String (owned, heap-allocated)");

    // String literal is &str
    let s3 = "rust";  // Type: &'static str (doesn't own, points to binary)
    println!("s3: {}", s3);
    println!("s3 type: &'static str (borrowed from binary)");

    // EXPLANATION:
    // - s1 and s2: Both are String, both allocate on heap, both own their data
    // - s3: &str literal stored in binary, never allocated, static lifetime
    //
    // String::from and .to_string() do the same thing:
    // Both allocate a new String on the heap
}

// EXERCISE 2: String to &str Conversion (SOLUTION)
fn exercise_2() {
    let s = String::from("hello");

    // Convert String to &str implicitly
    let r: &str = &s;
    println!("r: {}", r);

    // Or use as_str() explicitly
    let r2 = s.as_str();
    println!("r2: {}", r2);

    // s is still owned by us
    println!("s: {}", s);

    // EXPLANATION:
    // &String automatically coerces to &str (deref coercion)
    // This is why using &str in function signatures is safe
    // You can pass &String and it becomes &str automatically
}

// EXERCISE 3: &str to String Conversion (SOLUTION)
fn exercise_3() {
    let r = "hello";  // Type: &str

    // Convert &str to String (allocates new heap memory)
    let s = r.to_string();
    println!("s: {}", s);

    // Or using String::from (same thing)
    let s2 = String::from(r);
    println!("s2: {}", s2);

    // r is still valid (it's a literal)
    println!("r: {}", r);

    // EXPLANATION:
    // to_string() and String::from() both allocate a new String
    // This creates a copy of the data on the heap
    // The original &str is not consumed
    //
    // This is expensive because it allocates!
    // Only do this when you need to OWN the string
}

// EXERCISE 4: Function Flexibility with &str (SOLUTION)
fn exercise_4() {
    let owned = String::from("hello");
    let borrowed = "world";
    let sliced = &owned[..5];

    // All of these work!
    print_message(&owned);    // FIXED: pass &owned to convert to &str
    print_message(borrowed);  // OK: &str directly
    print_message(sliced);    // OK: &str from slice

    // EXPLANATION:
    // print_message takes &str parameter
    // &String coerces to &str automatically
    // String literal is already &str
    // String slice is already &str
    //
    // This is the flexibility of &str!
}

fn print_message(msg: &str) {
    println!("Message: {}", msg);
}

// EXERCISE 5: Function Parameters (SOLUTION)
fn exercise_5() {
    let s = String::from("rust");

    // DON'T do this (takes ownership):
    // takes_string_ownership(s);
    // println!("{}", s);  // ERROR: s was moved

    // DO this (borrows):
    borrows_string(&s);
    println!("{}", s);  // s still valid!

    // Call multiple times
    borrows_string(&s);  // OK, can call many times
    borrows_string(&s);  // Still OK!

    // EXPLANATION:
    // Taking ownership moves the value (function consumes it)
    // Borrowing lets the function use it without taking ownership
    // Borrowing is almost always the right choice for functions
    // (Unless the function needs to own the data for some reason)
}

fn takes_string_ownership(s: String) {
    println!("Owned: {}", s);
}  // s is dropped here, heap memory freed

fn borrows_string(s: &str) {
    println!("Borrowed: {}", s);
}

// EXERCISE 6: String Concatenation (SOLUTION)
fn exercise_6() {
    // Method 1: Using +
    let s1 = String::from("hello");
    let s2 = String::from("world");
    let s3 = s1 + " " + &s2;  // Note the &s2!
    println!("s3: {}", s3);

    // Note: s1 is no longer valid (moved into +)
    // println!("s1: {}", s1);  // ERROR: s1 was moved

    // Method 2: Using format! (better!)
    let s1 = String::from("hello");
    let s2 = String::from("world");
    let s3 = format!("{} {}", s1, s2);
    println!("s3: {}", s3);
    println!("s1: {}", s1);  // BOTH still valid!
    println!("s2: {}", s2);

    // EXPLANATION:
    // Method 1 (using +):
    // - First + takes ownership of s1, so s1 becomes invalid
    // - Need &s2 because second + only borrows
    // - Result is in s3
    //
    // Method 2 (using format!):
    // - format! doesn't take ownership
    // - All original strings still valid
    // - More readable and flexible
    // - Preferred choice!
}

// EXERCISE 7: Building Strings (SOLUTION)
fn exercise_7() {
    // Build a string incrementally
    let mut s = String::new();

    // Add characters
    s.push('h');
    s.push('i');
    println!("s: {}", s);

    // Add string slices
    s.push_str("!");
    s.push_str(" This is ");
    println!("s: {}", s);

    // Add from owned String
    let more = String::from("rust");
    s.push_str(&more);  // Need &more (it expects &str)
    println!("s: {}", s);

    // EXPLANATION:
    // push(char) - add single character
    // push_str(&str) - add string slice
    //
    // These methods are efficient because:
    // - They reuse the same String's heap allocation
    // - Don't create new allocations
    // - Don't move the string
    //
    // This is the efficient way to build strings!
}

// EXERCISE 8: String Methods (SOLUTION)
fn exercise_8() {
    let s = String::from("  hello world  ");

    // Trimming (returns &str, doesn't modify original)
    println!("trimmed: '{}'", s.trim());

    // Case conversion (returns String, allocates)
    println!("uppercase: {}", s.to_uppercase());
    println!("lowercase: {}", s.to_lowercase());

    // Iteration by characters (not bytes!)
    for c in s.chars() {
        print!("{} ", c);
    }
    println!();

    // Search
    if let Some(pos) = s.find("world") {
        println!("found 'world' at position {}", pos);
    }

    // Replace (returns String)
    let replaced = s.replace("world", "rust");
    println!("replaced: {}", replaced);

    // s is still valid (methods don't consume it)
    println!("s: {}", s);

    // EXPLANATION:
    // Methods like trim(), find() return &str (borrowed)
    // Methods like to_uppercase(), replace() return String (owned)
    // Methods like chars() return iterators
    //
    // All these methods borrow s, don't consume it
    // So s is still valid at the end
}

// EXERCISE 9: Slicing Strings (SOLUTION)
fn exercise_9() {
    let s = String::from("hello");

    // Slice the string
    let slice = &s[0..3];  // [h, e, l]
    println!("slice: {}", slice);

    // &s[0..3] is a &str, not a String
    // Type of slice is &str

    // Iterate by bytes
    let bytes = s.as_bytes();
    println!("bytes: {:?}", bytes);
    // [104, 101, 108, 108, 111] (ASCII values)

    // Iterate by characters
    for c in s.chars() {
        println!("char: {}", c);
    }

    // EXPLANATION:
    // Strings are UTF-8, so slicing by byte index
    // &s[0..3] gives bytes 0, 1, 2 (which happen to be h, e, l)
    //
    // Be careful with Unicode!
    // "🦀" (crab) is 4 bytes, not 1 character
    // &s[0..1] on "🦀hello" panics! (invalid UTF-8 boundary)
    //
    // Use chars() or char indices for Unicode-safe iteration
}

// EXERCISE 10: Return Types (SOLUTION)
fn exercise_10() {
    // Function returning owned String
    let owned = create_string();
    println!("owned: {}", owned);
    // We own it, can modify it
    // let mut owned = create_string();
    // owned.push_str("!");

    // Function returning borrowed &str
    let ref_borrowed = borrow_from_static();
    println!("ref_borrowed: {}", ref_borrowed);

    // We don't own it, can only read it
    // ref_borrowed.push_str("!");  // ERROR

    // EXPLANATION:
    // Return String when: the function creates the string
    // Return &str when: returning a reference to existing data
    //
    // Using String vs &str in return types:
    // - String: function owns the result, caller gets ownership
    // - &str: function returns a borrowed reference (careful with lifetimes!)
}

fn create_string() -> String {
    String::from("created")
}

fn borrow_from_static() -> &'static str {
    "static"
}

// EXERCISE 11: Common Conversions (SOLUTION)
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

    // Split into parts (returns Vec of &str)
    let words: Vec<&str> = s.split(' ').collect();
    println!("words: {:?}", words);

    // EXPLANATION:
    // These are common patterns:
    // - as_bytes() for working with bytes
    // - chars() for iterating characters
    // - collect() for gathering results
    // - split() for parsing strings
    //
    // Key: split() returns &str references, not owned Strings
    // This is efficient (no allocations) and safe (borrows from original)
}

// EXERCISE 12: Practical Example - Parse Command (SOLUTION)
fn exercise_12() {
    // Parse a command like "hello world test"
    let input = "hello world test";

    // Split by whitespace
    let parts: Vec<&str> = input.split_whitespace().collect();

    if !parts.is_empty() {
        let command = parts[0];
        let args = &parts[1..];

        println!("command: {}", command);
        println!("args: {:?}", args);
    }

    // EXPLANATION:
    // split_whitespace() returns an iterator of &str
    // Each &str references the original input (no allocations)
    // We collect them into a Vec<&str>
    //
    // This is efficient and practical!
    // All parts borrow from input, so:
    // - No extra allocations
    // - Very fast
    // - Safe (can't outlive input due to lifetimes)
}

fn main() {
    println!("String vs &str Solutions\n");

    println!("Exercise 1: String Creation");
    exercise_1();
    println!();

    println!("Exercise 2: String to &str Conversion");
    exercise_2();
    println!();

    println!("Exercise 3: &str to String Conversion");
    exercise_3();
    println!();

    println!("Exercise 4: Function Flexibility with &str");
    exercise_4();
    println!();

    println!("Exercise 5: Function Parameters");
    exercise_5();
    println!();

    println!("Exercise 6: String Concatenation");
    exercise_6();
    println!();

    println!("Exercise 7: Building Strings");
    exercise_7();
    println!();

    println!("Exercise 8: String Methods");
    exercise_8();
    println!();

    println!("Exercise 9: Slicing Strings");
    exercise_9();
    println!();

    println!("Exercise 10: Return Types");
    exercise_10();
    println!();

    println!("Exercise 11: Common Conversions");
    exercise_11();
    println!();

    println!("Exercise 12: Practical Example - Parse Command");
    exercise_12();
}
