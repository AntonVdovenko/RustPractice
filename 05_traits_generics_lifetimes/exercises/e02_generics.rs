/// Exercise 02: Generics
///
/// In this exercise, you'll work with generic functions, structs, and trait bounds.
///
/// Tasks:
/// 1. Create a generic function `largest()` that finds the largest item
/// 2. Create a generic struct `Point<T>` with x and y coordinates
/// 3. Create a generic struct `Pair<T, U>` with two different types
/// 4. Implement methods with trait bounds
/// 5. Implement a generic method that only works with certain types
///
/// Run with: rustc e02_generics.rs && ./e02_generics

// TODO: Create a generic function `largest()` that:
//   - Takes a slice &[T]
//   - Returns the largest item
//   - Requires T to implement PartialOrd and Copy
//   - Works with integers, floats, chars, etc.

// TODO: Create a generic struct Point<T>
//   - Fields: x: T, y: T
//   - Both coordinates have the same type

// TODO: Implement methods on Point<T>
//   - x() -> &T: return x coordinate
//   - y() -> &T: return y coordinate
//   - distance_from_origin() -> f64: (only if T implements numeric operations)

// TODO: Create a generic struct Pair<T, U>
//   - Fields: first: T, second: U
//   - Can hold different types

// TODO: Implement methods on Pair<T, U>
//   - first() -> &T
//   - second() -> &U
//   - swap() -> Pair<U, T> (swap the types)

// TODO: Create a Summable trait (or use std::ops::Add)
// TODO: Implement a sum_values() function that sums elements from a vector
//   - Only works with types that implement Summable (or Add + Default)
//   - Takes Vec<T> and returns T

// BONUS: Create a generic struct Buffer<T> with:
//   - A Vec<T> field
//   - push(), pop(), len(), is_empty() methods
//   - Only provide certain methods for certain types (using where clauses)

fn main() {
    println!("=== Generic Function ===");
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));

    println!("\n=== Generic Struct ===");
    let int_point = Point { x: 5, y: 10 };
    println!("Int point: ({}, {})", int_point.x(), int_point.y());

    let float_point = Point { x: 1.5, y: 2.5 };
    println!("Float point: ({}, {})", float_point.x(), float_point.y());

    println!("\n=== Pair with Different Types ===");
    let pair = Pair {
        first: 5,
        second: "hello",
    };
    println!("Pair: ({}, {})", pair.first(), pair.second());

    let swapped = pair.swap();
    println!("Swapped: ({}, {})", swapped.first(), swapped.second());

    println!("\n=== With Trait Bounds ===");
    let nums = vec![1, 2, 3, 4, 5];
    println!("Sum: {}", sum_values(nums));

    let floats = vec![1.1, 2.2, 3.3];
    println!("Sum of floats: {}", sum_values(floats));

    println!("\n=== Buffer Example ===");
    let mut buffer: Buffer<i32> = Buffer::new();
    buffer.push(10);
    buffer.push(20);
    buffer.push(30);
    println!("Buffer length: {}", buffer.len());
    println!("Popped: {:?}", buffer.pop());
    println!("Is empty: {}", buffer.is_empty());
}

// Helper function for display formatting with trait bounds
fn display_pair<T: std::fmt::Display, U: std::fmt::Display>(pair: &Pair<T, U>) {
    println!("({}, {})", pair.first(), pair.second());
}

// Run tests with: rustc --test e02_generics.rs && ./e02_generics
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest_numbers() {
        assert_eq!(largest(&[1, 5, 3, 2]), 5);
        assert_eq!(largest(&[100]), 100);
    }

    #[test]
    fn test_largest_chars() {
        assert_eq!(largest(&['a', 'z', 'm']), 'z');
    }

    #[test]
    fn test_point() {
        let p = Point { x: 5, y: 10 };
        assert_eq!(*p.x(), 5);
        assert_eq!(*p.y(), 10);
    }

    #[test]
    fn test_pair() {
        let p = Pair {
            first: 1,
            second: 2,
        };
        assert_eq!(*p.first(), 1);
        assert_eq!(*p.second(), 2);
    }

    #[test]
    fn test_sum_values() {
        assert_eq!(sum_values(vec![1, 2, 3]), 6);
        assert_eq!(sum_values(vec![1.0, 2.5, 2.5]), 6.0);
    }

    #[test]
    fn test_buffer() {
        let mut buf: Buffer<i32> = Buffer::new();
        assert!(buf.is_empty());
        buf.push(42);
        assert_eq!(buf.len(), 1);
        assert_eq!(buf.pop(), Some(42));
        assert!(buf.is_empty());
    }
}
