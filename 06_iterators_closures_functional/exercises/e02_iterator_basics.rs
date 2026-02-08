// Exercise 02: Iterator Basics
//
// Master the fundamental iterator methods and the Iterator trait:
// 1. Creating iterators: iter(), iter_mut(), into_iter()
// 2. Using iterator adaptors: map, filter, take, skip
// 3. Consuming adaptors: collect, sum, fold
// 4. Converting Python-style loops to iterator chains
//
// Instructions: Fill in the TODO sections to make the program compile and pass assertions.

// Exercise 1: Creating different types of iterators
fn exercise_1_iterator_types() {
    let v = vec![1, 2, 3, 4, 5];

    // TODO: Create an immutable iterator and print each element
    // Use iter() which borrows v immutably
    let mut iter1 = v.iter();
    assert_eq!(iter1.next(), Some(&1));
    assert_eq!(iter1.next(), Some(&2));

    // After using iter(), v should still be accessible
    assert_eq!(v.len(), 5);

    // TODO: Create a mutable iterator that modifies elements
    let mut v_mut = vec![1, 2, 3];
    let mut iter2 = v_mut.iter_mut();
    if let Some(first) = iter2.next() {
        *first *= 10;  // Modify through mutable reference
    }
    assert_eq!(v_mut[0], 10);

    // TODO: Create an owned iterator that consumes the vector
    let v_owned = vec![1, 2, 3];
    let mut iter3 = v_owned.into_iter();
    assert_eq!(iter3.next(), Some(1));
    // After into_iter(), v_owned is no longer accessible
    // This would fail: assert_eq!(v_owned.len(), 3);

    println!("✓ Exercise 1: Iterator types (iter, iter_mut, into_iter)");
}

// Exercise 2: map - Transform each element
fn exercise_2_map() {
    let numbers = vec![1, 2, 3, 4, 5];

    // TODO: Use map to square each number and collect into a new vector
    let squared: Vec<_> = numbers.iter().map(|&x| x * x).collect();
    assert_eq!(squared, vec![1, 4, 9, 16, 25]);

    // TODO: Use map to convert numbers to strings
    let strings: Vec<String> = numbers.iter().map(|&x| x.to_string()).collect();
    assert_eq!(strings, vec!["1", "2", "3", "4", "5"]);

    // TODO: Chain multiple maps: square, then multiply by 2
    let result: Vec<_> = numbers
        .iter()
        .map(|&x| x * x)
        .map(|x| x * 2)
        .collect();
    assert_eq!(result, vec![2, 8, 18, 32, 50]);

    println!("✓ Exercise 2: map - Transform elements");
}

// Exercise 3: filter - Keep matching elements
fn exercise_3_filter() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // TODO: Filter to keep only even numbers
    let evens: Vec<_> = numbers.iter().filter(|&&x| x % 2 == 0).copied().collect();
    assert_eq!(evens, vec![2, 4, 6, 8, 10]);

    // TODO: Filter to keep only numbers greater than 5
    let greater_than_five: Vec<_> = numbers.iter().filter(|&&x| x > 5).copied().collect();
    assert_eq!(greater_than_five, vec![6, 7, 8, 9, 10]);

    // TODO: Chain filter and map: keep even numbers and square them
    let squared_evens: Vec<_> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * x)
        .collect();
    assert_eq!(squared_evens, vec![4, 16, 36, 64, 100]);

    println!("✓ Exercise 3: filter - Keep matching elements");
}

// Exercise 4: take and skip
fn exercise_4_take_skip() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // TODO: Take the first 3 elements
    let first_three: Vec<_> = numbers.iter().take(3).copied().collect();
    assert_eq!(first_three, vec![1, 2, 3]);

    // TODO: Skip the first 5 elements
    let rest: Vec<_> = numbers.iter().skip(5).copied().collect();
    assert_eq!(rest, vec![6, 7, 8, 9, 10]);

    // TODO: Skip the first 3, then take the next 3 (elements 4, 5, 6)
    let middle: Vec<_> = numbers.iter().skip(3).take(3).copied().collect();
    assert_eq!(middle, vec![4, 5, 6]);

    // TODO: Combine all adaptors: skip 1, filter evens, take 2
    let result: Vec<_> = numbers
        .iter()
        .skip(1)
        .filter(|&&x| x % 2 == 0)
        .take(2)
        .copied()
        .collect();
    assert_eq!(result, vec![2, 4]);

    println!("✓ Exercise 4: take and skip");
}

// Exercise 5: collect into different types
fn exercise_5_collect_types() {
    let numbers = vec![1, 2, 3, 4, 5];

    // TODO: Collect into Vec
    let v: Vec<i32> = numbers.iter().copied().collect();
    assert_eq!(v, vec![1, 2, 3, 4, 5]);

    // TODO: Collect into a HashSet
    use std::collections::HashSet;
    let set: HashSet<_> = vec![1, 2, 2, 3, 3, 3].into_iter().collect();
    assert_eq!(set.len(), 3);
    assert!(set.contains(&1));
    assert!(set.contains(&2));
    assert!(set.contains(&3));

    // TODO: Collect into a HashMap from pairs
    use std::collections::HashMap;
    let pairs = vec![("a", 1), ("b", 2), ("c", 3)];
    let map: HashMap<&str, i32> = pairs.iter().copied().collect();
    assert_eq!(map.get("a"), Some(&1));
    assert_eq!(map.get("b"), Some(&2));

    // TODO: Collect into a String
    let chars = vec!['h', 'e', 'l', 'l', 'o'];
    let s: String = chars.iter().collect();
    assert_eq!(s, "hello");

    println!("✓ Exercise 5: collect into different types");
}

// Exercise 6: sum and fold - Accumulate values
fn exercise_6_sum_and_fold() {
    let numbers = vec![1, 2, 3, 4, 5];

    // TODO: Use sum to add all numbers
    let total: i32 = numbers.iter().sum();
    assert_eq!(total, 15);

    // TODO: Use fold to compute the product
    let product = numbers.iter().fold(1, |acc, &x| acc * x);
    assert_eq!(product, 120);

    // TODO: Use fold to build a string of comma-separated numbers
    let as_string = numbers.iter().fold(String::new(), |acc, &x| {
        if acc.is_empty() {
            x.to_string()
        } else {
            format!("{},{}", acc, x)
        }
    });
    assert_eq!(as_string, "1,2,3,4,5");

    // TODO: Use fold to count even numbers
    let even_count = numbers.iter().fold(0, |acc, &x| {
        if x % 2 == 0 {
            acc + 1
        } else {
            acc
        }
    });
    assert_eq!(even_count, 2);

    println!("✓ Exercise 6: sum and fold");
}

// Exercise 7: Python vs Rust - Converting loops to iterator chains
fn exercise_7_convert_python_style() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Python:
    // result = [x * 2 for x in numbers if x > 3]
    // Rust equivalent:
    let result: Vec<_> = numbers
        .iter()
        .filter(|&&x| x > 3)
        .map(|&x| x * 2)
        .collect();
    assert_eq!(result, vec![8, 10, 12, 14, 16, 18, 20]);

    // Python:
    // result = [x for x in numbers if x % 2 == 0 and x > 4]
    // Rust equivalent:
    let result2: Vec<_> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0 && x > 4)
        .copied()
        .collect();
    assert_eq!(result2, vec![6, 8, 10]);

    // Python:
    // result = [y for x in [[1,2,3], [4,5,6]] for y in x]
    // (flattening a nested list)
    // Rust equivalent with flat_map:
    let nested = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let result3: Vec<_> = nested.iter().flat_map(|v| v.iter()).copied().collect();
    assert_eq!(result3, vec![1, 2, 3, 4, 5, 6]);

    println!("✓ Exercise 7: Python-style loops converted to iterator chains");
}

// Exercise 8: any, all, find, position
fn exercise_8_search_methods() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // TODO: Check if any number is greater than 8
    let has_big = numbers.iter().any(|&x| x > 8);
    assert_eq!(has_big, true);

    // TODO: Check if all numbers are positive
    let all_positive = numbers.iter().all(|&x| x > 0);
    assert_eq!(all_positive, true);

    // TODO: Find the first even number
    let first_even = numbers.iter().find(|&&x| x % 2 == 0);
    assert_eq!(first_even, Some(&2));

    // TODO: Find the position of the first number greater than 5
    let pos = numbers.iter().position(|&x| x > 5);
    assert_eq!(pos, Some(5));  // Index 5 is the number 6

    // TODO: Count how many numbers are even
    let even_count = numbers.iter().filter(|&&x| x % 2 == 0).count();
    assert_eq!(even_count, 5);

    println!("✓ Exercise 8: any, all, find, position");
}

// Exercise 9: Chaining multiple operations
fn exercise_9_complex_chain() {
    let data = vec![10, 25, 30, 45, 50, 65, 70, 80, 90];

    // TODO: Create a chain that:
    // 1. Filters numbers greater than 30
    // 2. Maps to multiply by 2
    // 3. Filters results to keep only those less than 150
    // 4. Collects into a vector
    let result: Vec<_> = data
        .iter()
        .filter(|&&x| x > 30)
        .map(|&x| x * 2)
        .filter(|&x| x < 150)
        .collect();

    assert_eq!(result, vec![90, 100, 130, 140]);

    // TODO: Using fold, compute statistics:
    // Count items, sum, and find max in one pass
    let (count, sum, max) = data.iter().fold((0, 0, 0), |(count, sum, max), &x| {
        (count + 1, sum + x, max.max(x))
    });

    assert_eq!(count, 9);
    assert_eq!(sum, 465);
    assert_eq!(max, 90);

    println!("✓ Exercise 9: Complex chaining operations");
}

// Exercise 10: Real-world data transformation
fn exercise_10_real_world() {
    #[derive(Debug, Clone)]
    struct Sale {
        product: String,
        amount: f64,
        quantity: u32,
    }

    let sales = vec![
        Sale {
            product: "Laptop".into(),
            amount: 1200.0,
            quantity: 2,
        },
        Sale {
            product: "Mouse".into(),
            amount: 25.0,
            quantity: 10,
        },
        Sale {
            product: "Keyboard".into(),
            amount: 75.0,
            quantity: 5,
        },
        Sale {
            product: "Monitor".into(),
            amount: 400.0,
            quantity: 3,
        },
    ];

    // TODO: Calculate total revenue (amount * quantity) for all sales
    let total_revenue: f64 = sales
        .iter()
        .map(|s| s.amount * s.quantity as f64)
        .sum();
    assert!(total_revenue > 10000.0);

    // TODO: Get products with revenue > 1000, sorted by revenue
    let mut high_revenue: Vec<_> = sales
        .iter()
        .map(|s| (s.product.clone(), s.amount * s.quantity as f64))
        .filter(|(_, revenue)| *revenue > 1000.0)
        .collect();
    high_revenue.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    assert_eq!(high_revenue.len(), 3);
    assert_eq!(high_revenue[0].0, "Laptop");

    // TODO: Calculate average amount per sale
    let avg_amount = sales.iter().map(|s| s.amount).sum::<f64>() / sales.len() as f64;
    assert!(avg_amount > 400.0 && avg_amount < 430.0);

    println!("✓ Exercise 10: Real-world data transformation");
}

fn main() {
    println!("=== Iterator Basics Exercises ===\n");

    exercise_1_iterator_types();
    exercise_2_map();
    exercise_3_filter();
    exercise_4_take_skip();
    exercise_5_collect_types();
    exercise_6_sum_and_fold();
    exercise_7_convert_python_style();
    exercise_8_search_methods();
    exercise_9_complex_chain();
    exercise_10_real_world();

    println!("\n✓ All iterator basics exercises completed!");
}
