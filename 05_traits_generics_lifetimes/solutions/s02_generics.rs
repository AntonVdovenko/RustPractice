/// Solution 02: Generics
///
/// Complete solution demonstrating generic functions, structs, methods,
/// and trait bounds.

use std::ops::Add;

// Generic function to find the largest item
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];

    for &item in &items[1..] {
        if item > largest {
            largest = item;
        }
    }

    largest
}

// Generic Point struct - both coordinates have same type
struct Point<T> {
    x: T,
    y: T,
}

// Implement methods on Point<T>
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &T {
        &self.y
    }
}

// Implementation only for numeric types
impl<T: PartialOrd + Copy + Into<f64>> Point<T> {
    fn distance_from_origin(&self) -> f64 {
        let x: f64 = self.x.into();
        let y: f64 = self.y.into();
        (x * x + y * y).sqrt()
    }
}

// Generic Pair struct - can hold different types
struct Pair<T, U> {
    first: T,
    second: U,
}

// Implement methods on Pair<T, U>
impl<T, U> Pair<T, U> {
    fn first(&self) -> &T {
        &self.first
    }

    fn second(&self) -> &U {
        &self.second
    }

    fn swap(self) -> Pair<U, T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// Trait for summable types
trait Summable: Add<Output = Self> + Default + Copy {}

// Implement Summable for numeric types
impl Summable for i32 {}
impl Summable for i64 {}
impl Summable for f64 {}
impl Summable for f32 {}

// Sum values in a vector
fn sum_values<T: Summable>(items: Vec<T>) -> T {
    items.iter().fold(T::default(), |a, &b| a + b)
}

// Generic Buffer with methods
struct Buffer<T> {
    items: Vec<T>,
}

impl<T> Buffer<T> {
    fn new() -> Self {
        Buffer {
            items: Vec::new(),
        }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

// Methods only for Clone types
impl<T: Clone> Buffer<T> {
    fn duplicate_last(&self) -> Option<T> {
        self.items.last().cloned()
    }
}

fn main() {
    println!("=== Generic Function ===");
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));

    let floats = vec![1.5, 2.3, 0.9, 4.2];
    println!("Largest float: {}", largest(&floats));

    println!("\n=== Generic Struct ===");
    let int_point = Point { x: 5, y: 10 };
    println!("Int point: ({}, {})", int_point.x(), int_point.y());

    let float_point = Point { x: 1.5, y: 2.5 };
    println!("Float point: ({}, {})", float_point.x(), float_point.y());
    println!("Distance from origin: {:.2}", float_point.distance_from_origin());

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
    println!("Sum of floats: {:.1}", sum_values(floats));

    println!("\n=== Buffer Example ===");
    let mut buffer: Buffer<i32> = Buffer::new();
    buffer.push(10);
    buffer.push(20);
    buffer.push(30);
    println!("Buffer length: {}", buffer.len());
    println!("Buffer empty: {}", buffer.is_empty());
    println!("Popped: {:?}", buffer.pop());
    println!("Buffer length after pop: {}", buffer.len());
}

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
    fn test_largest_floats() {
        let result = largest(&[1.1, 2.5, 0.9]);
        assert!((result - 2.5).abs() < 0.01);
    }

    #[test]
    fn test_point() {
        let p = Point { x: 5, y: 10 };
        assert_eq!(*p.x(), 5);
        assert_eq!(*p.y(), 10);
    }

    #[test]
    fn test_point_distance() {
        let p = Point { x: 3.0, y: 4.0 };
        assert!((p.distance_from_origin() - 5.0).abs() < 0.01);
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
    fn test_pair_swap() {
        let p = Pair {
            first: 5,
            second: "hello",
        };
        let swapped = p.swap();
        assert_eq!(*swapped.first(), "hello");
        assert_eq!(*swapped.second(), 5);
    }

    #[test]
    fn test_sum_values_i32() {
        assert_eq!(sum_values(vec![1, 2, 3]), 6);
        assert_eq!(sum_values(vec![100, 50, 30]), 180);
    }

    #[test]
    fn test_sum_values_f64() {
        let result = sum_values(vec![1.0, 2.5, 2.5]);
        assert!((result - 6.0).abs() < 0.01);
    }

    #[test]
    fn test_buffer() {
        let mut buf: Buffer<i32> = Buffer::new();
        assert!(buf.is_empty());
        assert_eq!(buf.len(), 0);

        buf.push(42);
        assert_eq!(buf.len(), 1);
        assert!(!buf.is_empty());

        assert_eq!(buf.pop(), Some(42));
        assert!(buf.is_empty());
    }

    #[test]
    fn test_buffer_multiple() {
        let mut buf: Buffer<i32> = Buffer::new();
        buf.push(1);
        buf.push(2);
        buf.push(3);
        assert_eq!(buf.len(), 3);
        assert_eq!(buf.pop(), Some(3));
        assert_eq!(buf.pop(), Some(2));
        assert_eq!(buf.len(), 1);
    }
}
