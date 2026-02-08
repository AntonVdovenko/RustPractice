// SOLUTION: Exercise 02 - References and Borrowing
//
// These solutions fix borrowing errors and explain the rules.

// EXERCISE 1: Simple Immutable Borrow (FIXED)
fn exercise_1() {
    let s = String::from("hello");
    let r = &s;  // Immutable borrow

    println!("s: {}", s);  // OK: s can be used (borrow is immutable)
    println!("r: {}", r);  // OK: r is a reference

    // FIX EXPLANATION:
    // &s creates an immutable reference to s.
    // Both s and r can be used because:
    // 1. Immutable references don't prevent other operations
    // 2. r is just reading the data, not modifying
    // 3. The borrow doesn't end until r is last used
}

// EXERCISE 2: Mutable Borrow Needed (FIXED)
fn exercise_2() {
    let mut s = String::from("hello");

    modify_string(&mut s);  // FIXED: pass mutable reference

    println!("s: {}", s);
}

fn modify_string(s: &mut String) {  // FIXED: accept mutable reference
    s.push_str(" world");
}

// FIX EXPLANATION:
// The function needs to modify the string, so:
// 1. Accept &mut String parameter (mutable reference)
// 2. Call it with &mut s (pass mutable reference)
// 3. The function can now modify the string in place

// EXERCISE 3: Multiple Mutable Borrows (FIXED)
fn exercise_3() {
    let mut s = String::from("hello");

    let r1 = &mut s;
    r1.push_str(" world");
    println!("r1: {}", r1);  // r1 last used here

    // FIXED: Create r2 after r1 is done being used
    let r2 = &mut s;  // OK now! r1 is done
    r2.push_str("!");
    println!("r2: {}", r2);

    // FIX EXPLANATION:
    // The rule is: one mutable reference at a time.
    // But the rule only applies while the reference is ACTIVE.
    // Once r1 is done being used (after the println), the borrow ends.
    // Then we can create a new mutable reference r2.
    //
    // KEY INSIGHT: Borrows end at the last point where they're used,
    // not necessarily at the end of their scope!
}

// EXERCISE 4: Mutable and Immutable Together (FIXED)
fn exercise_4() {
    let mut s = String::from("hello");

    let immut = &s;      // Immutable borrow
    let immut2 = &s;
    println!("{}, {}", immut, immut2);  // immut last used here

    // FIXED: Create mutable reference after immutable borrows are done
    let mut_ref = &mut s;  // OK! immut and immut2 are done being used
    mut_ref.push_str(" world");
    println!("{}", mut_ref);

    // FIX EXPLANATION:
    // The rules are:
    // 1. Multiple immutable references are OK at the same time
    // 2. One mutable reference is OK by itself
    // 3. But NOT both mutable and immutable at the same time
    //
    // Once the immutable references are done being used,
    // we can create a mutable reference.
    // Borrows are based on usage, not scope.
}

// EXERCISE 5: References Going Out of Scope (FIXED)
fn exercise_5() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{}, {}", r1, r2);  // r1 and r2 last used here

    // FIXED: Now we can create a mutable reference
    // r1 and r2 are no longer active
    let mut_ref = &mut s;
    mut_ref.push_str(" world");
    println!("{}", mut_ref);

    // FIX EXPLANATION:
    // r1 and r2 end their borrow scope after the println! where they're last used.
    // Even though r1 and r2 are still in variable scope,
    // they're not borrowed anymore (not used).
    // So we can now create a mutable reference.
    //
    // This is called "non-lexical lifetimes" (NLL) in Rust.
    // Borrows end when they're no longer needed, not at scope end.
}

// EXERCISE 6: Borrow in Function (FIXED)
fn exercise_6() {
    let s = String::from("hello");

    print_string(&s);  // FIXED: pass reference, not owned value

    println!("s: {}", s);  // FIXED: s is still valid!
}

fn print_string(s: &str) {  // FIXED: accept reference
    println!("String: {}", s);
}

// FIX EXPLANATION:
// If a function only needs to READ data, use a reference (&str).
// This is much better than taking ownership.
// The original variable remains valid for us to use.
//
// Why is &str better than &String?
// Because &str is more flexible:
// - Works with &String (coerces automatically)
// - Works with &str string literals
// - Works with slices of String
// Use &str in function signatures, not &String!

// EXERCISE 7: Mutable Borrow in Function (FIXED)
fn exercise_7() {
    let mut s = String::from("hello");

    append_world(&mut s);  // FIXED: pass mutable reference

    println!("s: {}", s);  // s is still valid and modified
}

fn append_world(s: &mut String) {  // FIXED: accept mutable reference
    s.push_str(" world");
}

// FIX EXPLANATION:
// If a function needs to MODIFY data, use &mut T.
// This gives the function permission to change the data.
// The original owner still owns it; the function just borrows it mutably.
// This is safer than moving ownership.

// EXERCISE 8: Understanding Borrow Duration (FIXED)
fn exercise_8() {
    let mut s = String::from("hello");

    {
        let r = &s;
        println!("{}", r);
    }  // r goes out of scope and borrow ends

    let mut_ref = &mut s;  // FIXED: This IS OK!
    mut_ref.push_str(" world");

    println!("Final: {}", s);

    // FIX EXPLANATION:
    // r is an immutable reference that goes out of scope.
    // After the block, r is no longer in scope and the borrow is definitely over.
    // Now we can safely create a mutable reference.
    // This compiles!
}

// EXERCISE 9: Reference to Reference (FIXED)
fn exercise_9() {
    let s = String::from("hello");
    let r1 = &s;       // Reference to String
    let r2 = &r1;      // Reference to reference
    let r3 = &&r1;     // Reference to reference to reference (rare)

    println!("r1: {}", r1);
    println!("r2: {}", r2);
    println!("r3: {}", r3);

    // FIX EXPLANATION:
    // You can have references to references! Rust will automatically
    // dereference them when needed. This is rare but valid.
    //
    // In most cases, you don't need to do this explicitly.
    // The compiler handles dereferencing for you.
}

// EXERCISE 10: Returning References (FIXED)
fn exercise_10() {
    let s = String::from("hello");

    // For now, this works with 'static lifetimes
    // Full explanation requires learning about lifetimes (next module)
    let substring = get_substring(&s);

    println!("substring: {}", substring);
    println!("s: {}", s);
}

fn get_substring(s: &str) -> &str {  // Return a slice of the input
    // This works because we're returning a reference to data we borrowed
    // The returned reference is guaranteed to be valid (doesn't outlive the input)
    s
}

// FIX EXPLANATION:
// This function takes a reference and returns it.
// This works because the returned reference doesn't outlive the input.
// The lifetime is automatically tied to the parameter.
//
// Returning a reference to data the function CREATES would error:
// fn bad() -> &String {
//     let s = String::from("hello");
//     &s  // ERROR: returning reference to local variable
// }
// This fails because s is dropped when the function returns.
//
// We'll learn about lifetimes in Module 03, but the key idea:
// References must not outlive the data they reference.

// EXERCISE 11: Mutable Reference Scope (FIXED)
fn exercise_11() {
    let mut s = String::from("hello");

    let r = &mut s;
    r.push_str(" world");

    println!("r: {}", r);

    // FIXED: s is still valid, but we have a mutable reference
    // to it active, so we can't use s here
    // But we CAN print it through the reference r!

    // If we wanted to use s directly:
    // Drop the mutable reference first
    drop(r);  // Explicitly end the borrow
    println!("s: {}", s);  // Now s is accessible

    // FIX EXPLANATION:
    // While r is an active mutable reference to s, we can't use s directly.
    // The rule prevents us from having s and &mut s active at the same time.
    // Once we're done with r (use drop or let it go out of scope), we can use s again.
}

// EXERCISE 12: Fixing Multiple Borrows (FIXED)
fn exercise_12() {
    let mut s = String::from("hello");

    modify_multiple_times(&mut s);  // First call - borrows s mutably
    modify_multiple_times(&mut s);  // Second call - OK! Borrow from first call ended

    println!("s: {}", s);
}

fn modify_multiple_times(s: &mut String) {
    s.push_str("!");
}

// FIX EXPLANATION:
// We can call the same function multiple times with mutable references.
// Each call is separate:
// 1. First call: &mut s borrows s, function modifies, borrow ends
// 2. Second call: &mut s borrows s again, function modifies, borrow ends
// No overlap, so it's allowed.
//
// RULES RECAP:
// 1. You can have multiple IMMUTABLE references at the same time
// 2. You can have ONE mutable reference, but not alongside immutable ones
// 3. Borrows end when they're no longer USED (not just out of scope)
// 4. References must not outlive the data they reference

fn main() {
    println!("References and Borrowing Solutions\n");

    println!("Exercise 1: Simple Immutable Borrow");
    exercise_1();
    println!();

    println!("Exercise 2: Mutable Borrow Needed");
    exercise_2();
    println!();

    println!("Exercise 3: Multiple Mutable Borrows");
    exercise_3();
    println!();

    println!("Exercise 4: Mutable and Immutable Together");
    exercise_4();
    println!();

    println!("Exercise 5: References Going Out of Scope");
    exercise_5();
    println!();

    println!("Exercise 6: Borrow in Function");
    exercise_6();
    println!();

    println!("Exercise 7: Mutable Borrow in Function");
    exercise_7();
    println!();

    println!("Exercise 8: Understanding Borrow Duration");
    exercise_8();
    println!();

    println!("Exercise 9: Reference to Reference");
    exercise_9();
    println!();

    println!("Exercise 10: Returning References");
    exercise_10();
    println!();

    println!("Exercise 11: Mutable Reference Scope");
    exercise_11();
    println!();

    println!("Exercise 12: Fixing Multiple Borrows");
    exercise_12();
}
