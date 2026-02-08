// Exercise 01: Ownership
//
// Fix the ownership errors in this code. Pay attention to:
// - When ownership moves
// - When values become invalid
// - How to preserve ownership when needed
//
// Try to fix these WITHOUT using clone() first.
// Think about what the code SHOULD do.

// EXERCISE 1: Moved Value
fn exercise_1() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("s1: {}", s1);  // ERROR: s1 was moved to s2
    println!("s2: {}", s2);
}

// EXERCISE 2: Use After Move
fn exercise_2() {
    let s1 = String::from("hello");
    let s2 = s1;
    let s3 = s1;  // ERROR: s1 was already moved to s2

    println!("s2: {}", s2);
    println!("s3: {}", s3);
}

// EXERCISE 3: Moving Through Function
fn exercise_3() {
    let s = String::from("hello");
    takes_ownership(s);

    println!("s: {}", s);  // ERROR: s was moved into takes_ownership
}

fn takes_ownership(s: String) {
    println!("Took ownership of: {}", s);
}

// EXERCISE 4: Returning Ownership
fn exercise_4() {
    let s1 = String::from("hello");
    let s2 = s1;  // Ownership moves

    println!("s1: {}", s1);  // ERROR: s1 no longer owns the value
    println!("s2: {}", s2);
}

// EXERCISE 5: Multiple Moves
fn exercise_5() {
    let s = String::from("hello");

    let s1 = s;
    let s2 = s;  // ERROR: s already moved to s1
    let s3 = s;  // ERROR: s already moved

    println!("s1: {}", s1);
    println!("s2: {}", s2);
    println!("s3: {}", s3);
}

// EXERCISE 6: Return and Use
fn exercise_6() {
    let s1 = String::from("hello");
    let s2 = give_ownership(s1);  // s1 is moved into function, ownership returned as s2

    println!("s1: {}", s1);  // ERROR: s1 was moved
    println!("s2: {}", s2);
}

fn give_ownership(s: String) -> String {
    println!("Received: {}", s);
    s  // Returns ownership
}

// EXERCISE 7: Function Taking Ownership
fn exercise_7() {
    let v = vec![1, 2, 3, 4, 5];
    process_vector(v);

    println!("v: {:?}", v);  // ERROR: v was moved into process_vector
}

fn process_vector(vec: Vec<i32>) {
    println!("Processing vector with {} elements", vec.len());
}

// EXERCISE 8: Scope Issues
fn exercise_8() {
    let s: String;

    {
        let s_inner = String::from("hello");
        s = s_inner;  // Move from s_inner to s
    }  // s_inner goes out of scope

    println!("s: {}", s);  // Is this valid? Why or why not?
}

// EXERCISE 9: Shadowing vs Ownership
fn exercise_9() {
    let x = String::from("hello");
    let x = x;  // Shadowing - this is a move

    println!("x: {}", x);  // Is this valid?
}

// EXERCISE 10: Understanding Copy Types
fn exercise_10() {
    let x = 5;
    let y = x;  // i32 is Copy, so this is a copy, not a move

    println!("x: {}", x);  // This is OK
    println!("y: {}", y);

    // Now with String
    let s1 = String::from("hello");
    let s2 = s1;

    println!("s1: {}", s1);  // ERROR: s1 was moved
    println!("s2: {}", s2);
}

fn main() {
    println!("Uncomment exercises one at a time and fix them!");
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
}
