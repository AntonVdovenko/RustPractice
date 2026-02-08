// Exercise 02: References and Borrowing
//
// Fix the borrowing errors in this code. Focus on:
// - Using &T for immutable references
// - Using &mut T for mutable references
// - The borrowing rules: one mutable OR many immutable
// - Understanding when the compiler enforces these rules

// EXERCISE 1: Simple Immutable Borrow
fn exercise_1() {
    let s = String::from("hello");
    let r = &s;

    // Both can be used
    println!("s: {}", s);  // ERROR if s is borrowed mutably
    println!("r: {}", r);
}

// EXERCISE 2: Mutable Borrow Needed
fn exercise_2() {
    let mut s = String::from("hello");

    // This function needs to modify the string
    modify_string(s);  // ERROR: need to pass &mut s

    println!("s: {}", s);
}

fn modify_string(s: String) {  // Fix the signature too!
    // This should modify the string
    // But it takes ownership, which is wrong
}

// EXERCISE 3: Multiple Mutable Borrows (NOT ALLOWED)
fn exercise_3() {
    let mut s = String::from("hello");

    let r1 = &mut s;
    let r2 = &mut s;  // ERROR: cannot borrow s as mutable twice

    r1.push_str(" world");
    r2.push_str("!");
}

// EXERCISE 4: Mutable and Immutable Together (NOT ALLOWED)
fn exercise_4() {
    let mut s = String::from("hello");

    let immut = &s;      // Immutable borrow
    let mut_ref = &mut s;  // ERROR: cannot borrow as mutable with immutable ref alive

    println!("immut: {}", immut);
    mut_ref.push_str(" world");
}

// EXERCISE 5: References Going Out of Scope
fn exercise_5() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{}, {}", r1, r2);  // r1 and r2 last used here

    // After r1 and r2 are last used, they're no longer borrowed
    let mut_ref = &mut s;  // Is this OK? Why?
    mut_ref.push_str(" world");
    println!("{}", mut_ref);
}

// EXERCISE 6: Borrow in Function
fn exercise_6() {
    let s = String::from("hello");

    // This function just reads the string
    print_string(s);  // ERROR: should borrow, not take ownership

    println!("s: {}", s);  // Should still be valid!
}

fn print_string(s: String) {  // Fix signature
    println!("String: {}", s);
}

// EXERCISE 7: Mutable Borrow in Function
fn exercise_7() {
    let mut s = String::from("hello");

    // This function modifies the string
    append_world(s);  // ERROR: need to pass &mut s

    println!("s: {}", s);
}

fn append_world(s: String) {  // Fix signature
    // This should modify s in place
}

// EXERCISE 8: Understanding Borrow Duration
fn exercise_8() {
    let mut s = String::from("hello");

    {
        let r = &s;
        println!("{}", r);
    }  // r goes out of scope here, borrow ends

    let mut_ref = &mut s;  // Is this OK? Try it!
    mut_ref.push_str(" world");
}

// EXERCISE 9: Reference to Reference
fn exercise_9() {
    let s = String::from("hello");
    let r1 = &s;
    let r2 = &r1;  // Reference to reference

    println!("r1: {}", r1);
    println!("r2: {}", r2);
}

// EXERCISE 10: Returning References (This requires lifetimes - preview)
fn exercise_10() {
    let s = String::from("hello");

    // This function takes a reference and returns part of it
    let substring = get_substring(&s);

    println!("substring: {}", substring);
    println!("s: {}", s);
}

// What's wrong with this? Try to understand the issue.
// (Hint: We need to ensure the returned reference doesn't outlive the string)
fn get_substring(s: &String) -> &String {
    s
}

// EXERCISE 11: Mutable Reference Scope
fn exercise_11() {
    let mut s = String::from("hello");

    let r = &mut s;
    r.push_str(" world");

    println!("r: {}", r);

    // Can we use s here?
    println!("s: {}", s);  // ERROR? Why or why not?
}

// EXERCISE 12: Fixing Multiple Borrows
fn exercise_12() {
    let mut s = String::from("hello");

    modify_multiple_times(&mut s);
    modify_multiple_times(&mut s);  // Can we call this multiple times?

    println!("s: {}", s);
}

fn modify_multiple_times(s: &mut String) {
    s.push_str("!");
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
    // exercise_11();
    // exercise_12();
}
