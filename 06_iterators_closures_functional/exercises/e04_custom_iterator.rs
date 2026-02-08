// Exercise 04: Custom Iterator
//
// Implement the Iterator trait for custom types:
// 1. Fibonacci sequence generator
// 2. Range-like struct with custom iteration logic
// 3. Custom counting and filtering iterators
// 4. Chaining custom iterators with built-in methods
//
// Instructions: Complete the implementations and assertions.

// Exercise 1: Fibonacci Iterator
// TODO: Complete the Fibonacci implementation
struct Fibonacci {
    current: u32,
    next: u32,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { current: 0, next: 1 }
    }
}

// TODO: Implement the Iterator trait for Fibonacci
impl Iterator for Fibonacci {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.current;
        self.current = self.next;
        self.next = current + self.next;
        Some(current)
    }
}

fn exercise_1_fibonacci() {
    // TODO: Create a Fibonacci iterator and collect the first 6 numbers
    let fibs: Vec<u32> = Fibonacci::new().take(6).collect();
    assert_eq!(fibs, vec![0, 1, 1, 2, 3, 5]);

    // TODO: Use Fibonacci with filter
    let even_fibs: Vec<u32> = Fibonacci::new()
        .take(10)
        .filter(|&n| n % 2 == 0)
        .collect();
    assert_eq!(even_fibs, vec![0, 2, 8, 34]);

    // TODO: Use Fibonacci with map
    let doubled_fibs: Vec<u32> = Fibonacci::new().take(5).map(|n| n * 2).collect();
    assert_eq!(doubled_fibs, vec![0, 2, 2, 4, 6]);

    // TODO: Combine Fibonacci with other iterators using zip
    let pairs: Vec<(u32, usize)> = Fibonacci::new()
        .take(5)
        .zip(0..5)
        .map(|(fib, idx)| (fib, idx))
        .collect();
    assert_eq!(pairs[0], (0, 0));
    assert_eq!(pairs[1], (1, 1));
    assert_eq!(pairs[4], (3, 4));

    println!("✓ Exercise 1: Fibonacci iterator");
}

// Exercise 2: Range-like custom iterator
// TODO: Create a struct that iterates over a range with custom behavior
struct CountingRange {
    current: i32,
    end: i32,
    step: i32,
}

impl CountingRange {
    fn new(start: i32, end: i32, step: i32) -> Self {
        CountingRange {
            current: start,
            end,
            step,
        }
    }
}

// TODO: Implement Iterator for CountingRange
impl Iterator for CountingRange {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if (self.step > 0 && self.current < self.end)
            || (self.step < 0 && self.current > self.end)
        {
            let result = self.current;
            self.current += self.step;
            Some(result)
        } else {
            None
        }
    }
}

fn exercise_2_custom_range() {
    // TODO: Create a counting range from 0 to 10 with step 2
    let range: Vec<i32> = CountingRange::new(0, 10, 2).collect();
    assert_eq!(range, vec![0, 2, 4, 6, 8]);

    // TODO: Create a counting range from 10 to 0 with step -2
    let descending: Vec<i32> = CountingRange::new(10, 0, -2).collect();
    assert_eq!(descending, vec![10, 8, 6, 4, 2]);

    // TODO: Use CountingRange with map
    let squared: Vec<i32> = CountingRange::new(1, 6, 1).map(|x| x * x).collect();
    assert_eq!(squared, vec![1, 4, 9, 16, 25]);

    // TODO: Chain CountingRange with take
    let first_three: Vec<i32> = CountingRange::new(0, 100, 1).take(3).collect();
    assert_eq!(first_three, vec![0, 1, 2]);

    println!("✓ Exercise 2: Custom range iterator");
}

// Exercise 3: Repeat iterator (repeats a value N times)
// TODO: Create an iterator that repeats a value
struct Repeat<T: Clone> {
    value: T,
    remaining: usize,
}

impl<T: Clone> Repeat<T> {
    fn new(value: T, count: usize) -> Self {
        Repeat {
            value,
            remaining: count,
        }
    }
}

// TODO: Implement Iterator for Repeat
impl<T: Clone> Iterator for Repeat<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining > 0 {
            self.remaining -= 1;
            Some(self.value.clone())
        } else {
            None
        }
    }
}

fn exercise_3_repeat() {
    // TODO: Create a repeat iterator that repeats 42 four times
    let repeated: Vec<i32> = Repeat::new(42, 4).collect();
    assert_eq!(repeated, vec![42, 42, 42, 42]);

    // TODO: Repeat a string
    let names: Vec<&str> = Repeat::new("Alice", 3).collect();
    assert_eq!(names, vec!["Alice", "Alice", "Alice"]);

    // TODO: Use repeat with map
    let multiplied: Vec<i32> = Repeat::new(5, 3).map(|x| x * 2).collect();
    assert_eq!(multiplied, vec![10, 10, 10]);

    // TODO: Chain repeat with other iterators
    let combined: Vec<i32> = Repeat::new(1, 3).chain(Repeat::new(2, 2)).collect();
    assert_eq!(combined, vec![1, 1, 1, 2, 2]);

    println!("✓ Exercise 3: Repeat iterator");
}

// Exercise 4: Filtered range iterator (skips even numbers)
// TODO: Create a custom iterator that filters as it iterates
struct OddRange {
    current: i32,
    end: i32,
}

impl OddRange {
    fn new(start: i32, end: i32) -> Self {
        // Start at the first odd number >= start
        let current = if start % 2 == 0 { start + 1 } else { start };
        OddRange { current, end }
    }
}

// TODO: Implement Iterator for OddRange
impl Iterator for OddRange {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.end {
            let result = self.current;
            self.current += 2;  // Skip to next odd number
            Some(result)
        } else {
            None
        }
    }
}

fn exercise_4_filtered_iterator() {
    // TODO: Create an odd range from 0 to 10
    let odds: Vec<i32> = OddRange::new(0, 10).collect();
    assert_eq!(odds, vec![1, 3, 5, 7, 9]);

    // TODO: Create an odd range starting from odd number
    let odds2: Vec<i32> = OddRange::new(5, 15).collect();
    assert_eq!(odds2, vec![5, 7, 9, 11, 13]);

    // TODO: Combine with map
    let squared_odds: Vec<i32> = OddRange::new(1, 10).map(|x| x * x).collect();
    assert_eq!(squared_odds, vec![1, 9, 25, 49, 81]);

    println!("✓ Exercise 4: Filtered iterator");
}

// Exercise 5: Multi-type custom iterator (alternating values)
// TODO: Create an iterator that alternates between two values
struct Alternating<T: Clone> {
    a: T,
    b: T,
    toggle: bool,
    count: usize,
}

impl<T: Clone> Alternating<T> {
    fn new(a: T, b: T, count: usize) -> Self {
        Alternating {
            a,
            b,
            toggle: false,
            count,
        }
    }
}

// TODO: Implement Iterator for Alternating
impl<T: Clone> Iterator for Alternating<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count > 0 {
            self.count -= 1;
            self.toggle = !self.toggle;
            if self.toggle {
                Some(self.b.clone())
            } else {
                Some(self.a.clone())
            }
        } else {
            None
        }
    }
}

fn exercise_5_alternating() {
    // TODO: Create alternating iterator with integers
    let alt: Vec<i32> = Alternating::new(1, 2, 6).collect();
    assert_eq!(alt, vec![2, 1, 2, 1, 2, 1]);

    // TODO: Create alternating iterator with strings
    let alt_str: Vec<&str> = Alternating::new("Yes", "No", 4).collect();
    assert_eq!(alt_str, vec!["No", "Yes", "No", "Yes"]);

    println!("✓ Exercise 5: Alternating iterator");
}

// Exercise 6: Iterator with internal state (pairs of consecutive elements)
// TODO: Create an iterator that returns pairs of consecutive elements
struct ConsecutivePairs {
    data: Vec<i32>,
    index: usize,
}

impl ConsecutivePairs {
    fn new(data: Vec<i32>) -> Self {
        ConsecutivePairs { data, index: 0 }
    }
}

// TODO: Implement Iterator for ConsecutivePairs
impl Iterator for ConsecutivePairs {
    type Item = (i32, i32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index + 1 < self.data.len() {
            let result = (self.data[self.index], self.data[self.index + 1]);
            self.index += 1;
            Some(result)
        } else {
            None
        }
    }
}

fn exercise_6_consecutive_pairs() {
    // TODO: Create a consecutive pairs iterator
    let pairs: Vec<(i32, i32)> = ConsecutivePairs::new(vec![1, 2, 3, 4, 5]).collect();
    assert_eq!(pairs, vec![(1, 2), (2, 3), (3, 4), (4, 5)]);

    // TODO: Use with map to compute differences
    let differences: Vec<i32> = ConsecutivePairs::new(vec![10, 15, 20, 24]).map(|(a, b)| b - a).collect();
    assert_eq!(differences, vec![5, 5, 4]);

    println!("✓ Exercise 6: Consecutive pairs iterator");
}

// Exercise 7: Complex custom iterator - Cartesian product
// TODO: Create an iterator that produces Cartesian product of two ranges
struct CartesianProduct {
    x_range: (i32, i32),
    y_range: (i32, i32),
    current_x: i32,
    current_y: i32,
}

impl CartesianProduct {
    fn new(x_range: (i32, i32), y_range: (i32, i32)) -> Self {
        CartesianProduct {
            x_range,
            y_range,
            current_x: x_range.0,
            current_y: y_range.0,
        }
    }
}

// TODO: Implement Iterator for CartesianProduct
impl Iterator for CartesianProduct {
    type Item = (i32, i32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_x < self.x_range.1 {
            let result = (self.current_x, self.current_y);
            self.current_y += 1;
            if self.current_y >= self.y_range.1 {
                self.current_x += 1;
                self.current_y = self.y_range.0;
            }
            Some(result)
        } else {
            None
        }
    }
}

fn exercise_7_cartesian_product() {
    // TODO: Create a cartesian product of [0,2) x [0,3)
    let product: Vec<(i32, i32)> = CartesianProduct::new((0, 2), (0, 3)).collect();
    assert_eq!(
        product,
        vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
    );

    // TODO: Use product with filter to get only pairs where x < y
    let filtered: Vec<(i32, i32)> = CartesianProduct::new((0, 3), (0, 3))
        .filter(|(x, y)| x < y)
        .collect();
    assert_eq!(filtered, vec![(0, 1), (0, 2), (1, 2)]);

    println!("✓ Exercise 7: Cartesian product iterator");
}

// Exercise 8: Combining multiple custom iterators
fn exercise_8_combining_custom_iterators() {
    // Combine Fibonacci with CountingRange and other custom iterators
    let combined: Vec<(u32, i32)> = Fibonacci::new()
        .take(5)
        .zip(CountingRange::new(0, 10, 2))
        .collect();

    assert_eq!(combined[0], (0, 0));
    assert_eq!(combined[1], (1, 2));
    assert_eq!(combined[4], (3, 8));

    // Combine multiple custom iterators
    let all: Vec<i32> = CountingRange::new(0, 3, 1)
        .chain(OddRange::new(0, 5))
        .collect();
    assert_eq!(all, vec![0, 1, 2, 1, 3]);

    println!("✓ Exercise 8: Combining custom iterators");
}

// Exercise 9: Iterator adapter pattern - lazy evaluation
fn exercise_9_lazy_evaluation() {
    // Count how many times next() is called
    let mut count = 0;

    struct CountingFib {
        fib: Fibonacci,
        count: usize,
    }

    impl Iterator for CountingFib {
        type Item = u32;

        fn next(&mut self) -> Option<u32> {
            self.count += 1;
            self.fib.next()
        }
    }

    let mut cf = CountingFib {
        fib: Fibonacci::new(),
        count: 0,
    };

    // Mapping doesn't call next() yet (lazy)
    let lazy_iter = (&mut cf).take(3).map(|x| x * 2);

    assert_eq!(cf.count, 0);  // No calls yet

    // Collecting forces evaluation
    let _result: Vec<_> = lazy_iter.collect();

    assert_eq!(cf.count, 3);  // Now called 3 times

    println!("✓ Exercise 9: Lazy evaluation demonstration");
}

// Exercise 10: Real-world custom iterator - Parsing tokens
// TODO: Create a custom iterator for parsing
struct TokenIterator {
    input: String,
    pos: usize,
}

impl TokenIterator {
    fn new(input: String) -> Self {
        TokenIterator { input, pos: 0 }
    }
}

// TODO: Implement Iterator for TokenIterator
impl Iterator for TokenIterator {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        // Skip whitespace
        while self.pos < self.input.len() && self.input.chars().nth(self.pos).unwrap().is_whitespace() {
            self.pos += 1;
        }

        if self.pos >= self.input.len() {
            return None;
        }

        let start = self.pos;
        while self.pos < self.input.len() && !self.input.chars().nth(self.pos).unwrap().is_whitespace() {
            self.pos += 1;
        }

        Some(self.input[start..self.pos].to_string())
    }
}

fn exercise_10_token_iterator() {
    // TODO: Parse tokens from a string
    let tokens: Vec<String> = TokenIterator::new("hello world rust iterator".to_string()).collect();
    assert_eq!(tokens, vec!["hello", "world", "rust", "iterator"]);

    // TODO: Use with map to convert to uppercase
    let upper: Vec<String> = TokenIterator::new("one two three".to_string())
        .map(|s| s.to_uppercase())
        .collect();
    assert_eq!(upper, vec!["ONE", "TWO", "THREE"]);

    // TODO: Use with filter
    let long_words: Vec<String> = TokenIterator::new("a bb ccc dddd".to_string())
        .filter(|w| w.len() > 2)
        .collect();
    assert_eq!(long_words, vec!["ccc", "dddd"]);

    println!("✓ Exercise 10: Token iterator");
}

fn main() {
    println!("=== Custom Iterator Exercises ===\n");

    exercise_1_fibonacci();
    exercise_2_custom_range();
    exercise_3_repeat();
    exercise_4_filtered_iterator();
    exercise_5_alternating();
    exercise_6_consecutive_pairs();
    exercise_7_cartesian_product();
    exercise_8_combining_custom_iterators();
    exercise_9_lazy_evaluation();
    exercise_10_token_iterator();

    println!("\n✓ All custom iterator exercises completed!");
}
