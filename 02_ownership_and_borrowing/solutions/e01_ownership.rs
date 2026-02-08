// SOLUTION: Exercise 01 - Ownership
//
// These solutions demonstrate the fixes and explain why each works.

// EXERCISE 1: Moved Value (FIXED)
fn exercise_1() {
    let s1 = String::from("hello");
    let s2 = s1;  // s1 MOVES to s2, s1 is now invalid

    // WRONG: println!("s1: {}", s1);  // s1 is invalid after move
    println!("s2: {}", s2);

    // FIX EXPLANATION:
    // When we do "let s2 = s1;", ownership moves from s1 to s2.
    // s1 is invalidated. We cannot access s1 anymore.
    // The string data is still alive (owned by s2), but s1 is no longer its owner.
}

// EXERCISE 2: Use After Move (FIXED)
fn exercise_2() {
    let s1 = String::from("hello");
    let s2 = s1;  // s1 moves to s2

    // FIX: Don't try to assign s1 again
    // The first move "let s2 = s1" already consumed s1
    // s1 cannot be used to create s3
    let s3 = String::from("third");  // Create a new String instead

    println!("s2: {}", s2);
    println!("s3: {}", s3);

    // FIX EXPLANATION:
    // Each value can only be moved once. Once s1 is moved to s2,
    // s1 is invalid. We cannot assign it anywhere else.
    // If we need another string, we must create one (or clone).
}

// EXERCISE 3: Moving Through Function (FIXED)
fn exercise_3() {
    let s = String::from("hello");
    takes_ownership(s);  // Ownership moves into function

    // WRONG: println!("s: {}", s);  // s is moved, invalid
    println!("Done - ownership was transferred to takes_ownership");

    // FIX EXPLANATION:
    // When we call "takes_ownership(s)", the value s MOVES into the function.
    // The function now owns the string. When the function returns, s is dropped.
    // We can't use s after calling the function.
    //
    // ALTERNATIVE: Use borrows instead (next exercise).
}

fn takes_ownership(s: String) {
    println!("Took ownership of: {}", s);
}  // s is dropped here

// EXERCISE 4: Returning Ownership (FIXED)
fn exercise_4() {
    let s1 = String::from("hello");
    let s2 = s1;  // s1 moves to s2

    // FIX: Don't try to use s1 after it's moved
    // Instead, use s2 which is now the owner
    println!("s2: {}", s2);

    // FIX EXPLANATION:
    // After "let s2 = s1;", s1 is no longer the owner.
    // s2 is the new owner. We must use s2, not s1.
}

// EXERCISE 5: Multiple Moves (FIXED)
fn exercise_5() {
    let s = String::from("hello");

    let s1 = s;    // s moves to s1
    // After this, s is invalid, so we cannot move it elsewhere

    let s2 = String::from("world");  // Create a new string instead
    let s3 = String::from("rust");   // Create another new string

    println!("s1: {}", s1);
    println!("s2: {}", s2);
    println!("s3: {}", s3);

    // FIX EXPLANATION:
    // Each value can only have one owner at a time.
    // When s moves to s1, s becomes invalid.
    // We cannot create s2 from s or s3 from s.
    // To get multiple values, create them separately.
}

// EXERCISE 6: Return and Use (FIXED)
fn exercise_6() {
    let s1 = String::from("hello");
    let s2 = give_ownership(s1);  // s1 moves in, ownership returned as s2

    // FIX: Don't use s1, use s2 instead
    println!("s2: {}", s2);

    // FIX EXPLANATION:
    // When we call "give_ownership(s1)", ownership moves into the function.
    // The function returns ownership via the return value, which we assign to s2.
    // So s2 now owns the string, not s1.
    // This is how ownership can "return" from a function.
}

fn give_ownership(s: String) -> String {
    println!("Received: {}", s);
    s  // Returns ownership to the caller
}

// EXERCISE 7: Function Taking Ownership (FIXED)
fn exercise_7() {
    let v = vec![1, 2, 3, 4, 5];
    process_vector(v);  // v moves into function

    // FIX: Don't use v after passing it
    // println!("v: {:?}", v);  // This would error - v is moved

    println!("Vector was processed");

    // ALTERNATIVE: Use a reference instead
    let v2 = vec![1, 2, 3, 4, 5];
    process_vector_ref(&v2);  // Borrow instead of move
    println!("v2: {:?}", v2);  // v2 still valid!

    // FIX EXPLANATION:
    // When we pass a value to a function that takes ownership,
    // the value moves into the function. It's no longer ours.
    // If we still need it, pass a reference instead (&v2).
}

fn process_vector(vec: Vec<i32>) {
    println!("Processing vector with {} elements", vec.len());
}

fn process_vector_ref(vec: &[i32]) {  // Borrow instead
    println!("Processing vector with {} elements", vec.len());
}

// EXERCISE 8: Scope Issues (FIXED)
fn exercise_8() {
    let s: String;

    {
        let s_inner = String::from("hello");
        s = s_inner;  // Move from s_inner to s
    }  // s_inner goes out of scope, but s still owns the data

    println!("s: {}", s);  // This IS VALID!

    // FIX EXPLANATION:
    // When we do "s = s_inner", ownership MOVES from s_inner to s.
    // Although s_inner goes out of scope, the data is now owned by s.
    // s is still in scope and owns the string, so it's valid.
    // The string is only dropped when s goes out of scope.
    //
    // KEY INSIGHT: Ownership follows the data, not the variable name.
}

// EXERCISE 9: Shadowing vs Ownership (FIXED)
fn exercise_9() {
    let x = String::from("hello");
    let x = x;  // Move (shadowing the variable, but still a move)

    println!("x: {}", x);  // This IS VALID!

    // FIX EXPLANATION:
    // This looks odd, but "let x = x" moves the string to a new binding also named x.
    // The original x binding goes out of scope (shadowed), but the new x binding
    // now owns the string. So x is still valid!
    //
    // More practically, this would be used like:
    // let x = String::from("hello");
    // let x = x.to_uppercase();  // Move and transform
    // println!("{}", x);  // Still valid
}

// EXERCISE 10: Understanding Copy Types (FIXED)
fn exercise_10() {
    // Stack types (Copy)
    let x = 5;
    let y = x;  // i32 is Copy - this is a copy, not a move

    println!("x: {}", x);  // x is STILL VALID
    println!("y: {}", y);

    // FIX EXPLANATION:
    // i32 implements the Copy trait. Copy types are duplicated on assignment.
    // This is fast because they're small and stack-allocated.
    // Both x and y are valid and independent.

    // Heap types (NOT Copy)
    let s1 = String::from("hello");
    let s2 = s1;  // String is NOT Copy - this is a MOVE

    // FIX: Don't use s1
    // println!("s1: {}", s1);  // ERROR: s1 was moved

    println!("s2: {}", s2);

    // FIX EXPLANATION:
    // String is NOT Copy. When we assign it, ownership MOVES.
    // s1 becomes invalid. s2 is now the owner.
    //
    // Why the difference?
    // - Copy types (i32): Small, fixed size, fast to duplicate
    // - Non-Copy types (String): Large, heap-allocated, expensive to copy
    // - Rust uses moves for non-Copy to avoid expensive allocations.
}

fn main() {
    println!("Ownership Solutions\n");

    println!("Exercise 1: Moved Value");
    exercise_1();
    println!();

    println!("Exercise 2: Use After Move");
    exercise_2();
    println!();

    println!("Exercise 3: Moving Through Function");
    exercise_3();
    println!();

    println!("Exercise 4: Returning Ownership");
    exercise_4();
    println!();

    println!("Exercise 5: Multiple Moves");
    exercise_5();
    println!();

    println!("Exercise 6: Return and Use");
    exercise_6();
    println!();

    println!("Exercise 7: Function Taking Ownership");
    exercise_7();
    println!();

    println!("Exercise 8: Scope Issues");
    exercise_8();
    println!();

    println!("Exercise 9: Shadowing vs Ownership");
    exercise_9();
    println!();

    println!("Exercise 10: Understanding Copy Types");
    exercise_10();
}
