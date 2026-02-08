// Solution 04: Custom Iterator

struct Fibonacci {
    current: u32,
    next: u32,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { current: 0, next: 1 }
    }
}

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
    let fibs: Vec<u32> = Fibonacci::new().take(6).collect();
    assert_eq!(fibs, vec![0, 1, 1, 2, 3, 5]);

    let even_fibs: Vec<u32> = Fibonacci::new()
        .take(10)
        .filter(|&n| n % 2 == 0)
        .collect();
    assert_eq!(even_fibs, vec![0, 2, 8, 34]);

    let doubled_fibs: Vec<u32> = Fibonacci::new().take(5).map(|n| n * 2).collect();
    assert_eq!(doubled_fibs, vec![0, 2, 2, 4, 6]);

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
    let range: Vec<i32> = CountingRange::new(0, 10, 2).collect();
    assert_eq!(range, vec![0, 2, 4, 6, 8]);

    let descending: Vec<i32> = CountingRange::new(10, 0, -2).collect();
    assert_eq!(descending, vec![10, 8, 6, 4, 2]);

    let squared: Vec<i32> = CountingRange::new(1, 6, 1).map(|x| x * x).collect();
    assert_eq!(squared, vec![1, 4, 9, 16, 25]);

    let first_three: Vec<i32> = CountingRange::new(0, 100, 1).take(3).collect();
    assert_eq!(first_three, vec![0, 1, 2]);

    println!("✓ Exercise 2: Custom range iterator");
}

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
    let repeated: Vec<i32> = Repeat::new(42, 4).collect();
    assert_eq!(repeated, vec![42, 42, 42, 42]);

    let names: Vec<&str> = Repeat::new("Alice", 3).collect();
    assert_eq!(names, vec!["Alice", "Alice", "Alice"]);

    let multiplied: Vec<i32> = Repeat::new(5, 3).map(|x| x * 2).collect();
    assert_eq!(multiplied, vec![10, 10, 10]);

    let combined: Vec<i32> = Repeat::new(1, 3).chain(Repeat::new(2, 2)).collect();
    assert_eq!(combined, vec![1, 1, 1, 2, 2]);

    println!("✓ Exercise 3: Repeat iterator");
}

struct OddRange {
    current: i32,
    end: i32,
}

impl OddRange {
    fn new(start: i32, end: i32) -> Self {
        let current = if start % 2 == 0 { start + 1 } else { start };
        OddRange { current, end }
    }
}

impl Iterator for OddRange {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.end {
            let result = self.current;
            self.current += 2;
            Some(result)
        } else {
            None
        }
    }
}

fn exercise_4_filtered_iterator() {
    let odds: Vec<i32> = OddRange::new(0, 10).collect();
    assert_eq!(odds, vec![1, 3, 5, 7, 9]);

    let odds2: Vec<i32> = OddRange::new(5, 15).collect();
    assert_eq!(odds2, vec![5, 7, 9, 11, 13]);

    let squared_odds: Vec<i32> = OddRange::new(1, 10).map(|x| x * x).collect();
    assert_eq!(squared_odds, vec![1, 9, 25, 49, 81]);

    println!("✓ Exercise 4: Filtered iterator");
}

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
    let alt: Vec<i32> = Alternating::new(1, 2, 6).collect();
    assert_eq!(alt, vec![2, 1, 2, 1, 2, 1]);

    let alt_str: Vec<&str> = Alternating::new("Yes", "No", 4).collect();
    assert_eq!(alt_str, vec!["No", "Yes", "No", "Yes"]);

    println!("✓ Exercise 5: Alternating iterator");
}

struct ConsecutivePairs {
    data: Vec<i32>,
    index: usize,
}

impl ConsecutivePairs {
    fn new(data: Vec<i32>) -> Self {
        ConsecutivePairs { data, index: 0 }
    }
}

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
    let pairs: Vec<(i32, i32)> = ConsecutivePairs::new(vec![1, 2, 3, 4, 5]).collect();
    assert_eq!(pairs, vec![(1, 2), (2, 3), (3, 4), (4, 5)]);

    let differences: Vec<i32> = ConsecutivePairs::new(vec![10, 15, 20, 24]).map(|(a, b)| b - a).collect();
    assert_eq!(differences, vec![5, 5, 4]);

    println!("✓ Exercise 6: Consecutive pairs iterator");
}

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
    let product: Vec<(i32, i32)> = CartesianProduct::new((0, 2), (0, 3)).collect();
    assert_eq!(
        product,
        vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
    );

    let filtered: Vec<(i32, i32)> = CartesianProduct::new((0, 3), (0, 3))
        .filter(|(x, y)| x < y)
        .collect();
    assert_eq!(filtered, vec![(0, 1), (0, 2), (1, 2)]);

    println!("✓ Exercise 7: Cartesian product iterator");
}

fn exercise_8_combining_custom_iterators() {
    let combined: Vec<(u32, i32)> = Fibonacci::new()
        .take(5)
        .zip(CountingRange::new(0, 10, 2))
        .collect();

    assert_eq!(combined[0], (0, 0));
    assert_eq!(combined[1], (1, 2));
    assert_eq!(combined[4], (3, 8));

    let all: Vec<i32> = CountingRange::new(0, 3, 1)
        .chain(OddRange::new(0, 5))
        .collect();
    assert_eq!(all, vec![0, 1, 2, 1, 3]);

    println!("✓ Exercise 8: Combining custom iterators");
}

fn exercise_9_lazy_evaluation() {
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

    let lazy_iter = (&mut cf).take(3).map(|x| x * 2);

    assert_eq!(cf.count, 0);

    let _result: Vec<_> = lazy_iter.collect();

    assert_eq!(cf.count, 3);

    println!("✓ Exercise 9: Lazy evaluation demonstration");
}

struct TokenIterator {
    input: String,
    pos: usize,
}

impl TokenIterator {
    fn new(input: String) -> Self {
        TokenIterator { input, pos: 0 }
    }
}

impl Iterator for TokenIterator {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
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
    let tokens: Vec<String> = TokenIterator::new("hello world rust iterator".to_string()).collect();
    assert_eq!(tokens, vec!["hello", "world", "rust", "iterator"]);

    let upper: Vec<String> = TokenIterator::new("one two three".to_string())
        .map(|s| s.to_uppercase())
        .collect();
    assert_eq!(upper, vec!["ONE", "TWO", "THREE"]);

    let long_words: Vec<String> = TokenIterator::new("a bb ccc dddd".to_string())
        .filter(|w| w.len() > 2)
        .collect();
    assert_eq!(long_words, vec!["ccc", "dddd"]);

    println!("✓ Exercise 10: Token iterator");
}

fn main() {
    println!("=== Custom Iterator Solutions ===\n");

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

    println!("\n✓ All custom iterator solutions completed!");
}
