// Solution 03: Iterator Advanced

fn exercise_1_zip() {
    let names = vec!["Alice", "Bob", "Charlie"];
    let ages = vec![25, 30, 35];

    let people: Vec<_> = names.iter().zip(ages.iter()).collect();

    assert_eq!(people.len(), 3);
    assert_eq!(people[0], (&"Alice", &25));
    assert_eq!(people[1], (&"Bob", &30));
    assert_eq!(people[2], (&"Charlie", &35));

    let formatted: Vec<String> = names
        .iter()
        .zip(ages.iter())
        .map(|(name, age)| format!("{} is {} years old", name, age))
        .collect();

    assert_eq!(formatted[0], "Alice is 25 years old");
    assert_eq!(formatted[1], "Bob is 30 years old");

    let cities = vec!["NYC", "LA", "SF"];
    let all_data: Vec<_> = names
        .iter()
        .zip(ages.iter())
        .zip(cities.iter())
        .map(|((name, age), city)| (name, age, city))
        .collect();

    assert_eq!(all_data[0], (&"Alice", &25, &"NYC"));
    assert_eq!(all_data[1], (&"Bob", &30, &"LA"));

    println!("✓ Exercise 1: zip - Combine iterators");
}

fn exercise_2_chain() {
    let vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];
    let vec3 = vec![7, 8, 9];

    let combined: Vec<_> = vec1.iter().chain(vec2.iter()).copied().collect();
    assert_eq!(combined, vec![1, 2, 3, 4, 5, 6]);

    let all: Vec<_> = vec1
        .iter()
        .chain(vec2.iter())
        .chain(vec3.iter())
        .copied()
        .collect();
    assert_eq!(all, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);

    let a = vec![1, 2];
    let b = 3..5;
    let combined2: Vec<_> = a.iter().copied().chain(b).collect();
    assert_eq!(combined2, vec![1, 2, 3, 4]);

    println!("✓ Exercise 2: chain - Concatenate iterators");
}

fn exercise_3_enumerate() {
    let colors = vec!["red", "green", "blue"];

    let indexed: Vec<_> = colors.iter().enumerate().collect();

    assert_eq!(indexed[0], (0, &"red"));
    assert_eq!(indexed[1], (1, &"green"));
    assert_eq!(indexed[2], (2, &"blue"));

    let descriptions: Vec<String> = colors
        .iter()
        .enumerate()
        .map(|(idx, color)| format!("{}. {}", idx + 1, color))
        .collect();

    assert_eq!(descriptions[0], "1. red");
    assert_eq!(descriptions[1], "2. green");
    assert_eq!(descriptions[2], "3. blue");

    let position = colors
        .iter()
        .enumerate()
        .find(|(_, &color)| color == "blue")
        .map(|(idx, _)| idx);

    assert_eq!(position, Some(2));

    println!("✓ Exercise 3: enumerate - Add index information");
}

fn exercise_4_flat_map() {
    let words = vec!["hello", "world"];
    let chars: Vec<char> = words.iter().flat_map(|word| word.chars()).collect();

    assert_eq!(chars.len(), 10);
    assert_eq!(chars[0], 'h');
    assert_eq!(chars[6], 'w');

    let ranges = vec![1..3, 4..6, 7..9];
    let expanded: Vec<_> = ranges.iter().flat_map(|r| r.clone()).collect();
    assert_eq!(expanded, vec![1, 2, 4, 5, 7, 8]);

    let maybe_numbers = vec![Some(1), None, Some(2), Some(3), None];
    let unwrapped: Vec<_> = maybe_numbers.iter().flat_map(|x| x).collect();
    assert_eq!(unwrapped, vec![&1, &2, &3]);

    #[derive(Clone)]
    struct Student {
        name: String,
        courses: Vec<String>,
    }

    let students = vec![
        Student {
            name: "Alice".into(),
            courses: vec!["Math".into(), "Physics".into()],
        },
        Student {
            name: "Bob".into(),
            courses: vec!["Chemistry".into()],
        },
    ];

    let all_courses: Vec<String> = students
        .iter()
        .flat_map(|s| s.courses.iter().cloned())
        .collect();

    assert_eq!(all_courses.len(), 3);
    assert!(all_courses.contains(&"Math".to_string()));
    assert!(all_courses.contains(&"Chemistry".to_string()));

    println!("✓ Exercise 4: flat_map - Map and flatten");
}

fn exercise_5_chunks_and_windows() {
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];

    let chunks: Vec<&[i32]> = data.chunks(3).collect();
    assert_eq!(chunks.len(), 3);
    assert_eq!(chunks[0], &[1, 2, 3]);
    assert_eq!(chunks[1], &[4, 5, 6]);
    assert_eq!(chunks[2], &[7, 8, 9]);

    let chunk_sums: Vec<i32> = data.chunks(3).map(|chunk| chunk.iter().sum()).collect();
    assert_eq!(chunk_sums, vec![6, 15, 24]);

    let windows: Vec<&[i32]> = data.windows(2).collect();
    assert_eq!(windows.len(), 8);
    assert_eq!(windows[0], &[1, 2]);
    assert_eq!(windows[1], &[2, 3]);

    let differences: Vec<i32> = data.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(differences, vec![1, 1, 1, 1, 1, 1, 1, 1]);

    let increasing: Vec<&[i32]> = data.windows(2).filter(|w| w[0] < w[1]).collect();
    assert_eq!(increasing.len(), 8);

    println!("✓ Exercise 5: chunks and windows");
}

fn exercise_6_peekable() {
    use std::iter::Peekable;

    let numbers = vec![1, 2, 3, 4, 5];
    let mut iter = numbers.iter().peekable();

    assert_eq!(iter.peek(), Some(&&1));
    assert_eq!(iter.peek(), Some(&&1));

    assert_eq!(iter.next(), Some(&1));
    assert_eq!(iter.peek(), Some(&&2));

    let mut small_iter = vec![1].iter().peekable();
    assert_eq!(small_iter.peek(), Some(&&1));
    small_iter.next();
    assert_eq!(small_iter.peek(), None);

    let data = vec![1, 1, 2, 2, 2, 3, 4, 4];
    let mut iter = data.iter().peekable();
    let mut unique_runs = Vec::new();

    while let Some(&current) = iter.next() {
        let mut count = 1;
        while let Some(&&next) = iter.peek() {
            if next == *current {
                count += 1;
                iter.next();
            } else {
                break;
            }
        }
        unique_runs.push((current, count));
    }

    assert_eq!(unique_runs, vec![(1, 2), (2, 3), (3, 1), (4, 2)]);

    println!("✓ Exercise 6: peekable - Look ahead");
}

fn exercise_7_multidimensional() {
    let grid = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];

    let flat: Vec<_> = grid.iter().flat_map(|row| row.iter()).copied().collect();
    assert_eq!(flat, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);

    let total: i32 = grid.iter().flat_map(|row| row.iter()).sum();
    assert_eq!(total, 45);

    let max = grid
        .iter()
        .flat_map(|row| row.iter())
        .max()
        .copied()
        .unwrap();
    assert_eq!(max, 9);

    let diagonal: Vec<i32> = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter(move |(j, _)| i == *j)
                .map(|(_, &val)| val)
        })
        .collect();
    assert_eq!(diagonal, vec![1, 5, 9]);

    let transposed: Vec<Vec<i32>> = (0..grid[0].len())
        .map(|col| grid.iter().map(|row| row[col]).collect())
        .collect();

    assert_eq!(transposed, vec![vec![1, 4, 7], vec![2, 5, 8], vec![3, 6, 9]]);

    println!("✓ Exercise 7: Multi-dimensional data processing");
}

fn exercise_8_complex_chains() {
    #[derive(Clone)]
    struct DataPoint {
        id: usize,
        values: Vec<i32>,
        category: String,
    }

    let data = vec![
        DataPoint {
            id: 1,
            values: vec![10, 20, 30],
            category: "A".into(),
        },
        DataPoint {
            id: 2,
            values: vec![5, 15],
            category: "B".into(),
        },
        DataPoint {
            id: 3,
            values: vec![100, 200],
            category: "A".into(),
        },
    ];

    let large_values: Vec<_> = data
        .iter()
        .flat_map(|point| point.values.iter())
        .filter(|&&v| v > 20)
        .copied()
        .collect();

    assert_eq!(large_values, vec![30, 100, 200]);

    use std::collections::HashMap;
    let mut by_category: HashMap<String, i32> = HashMap::new();

    for point in &data {
        let sum: i32 = point.values.iter().sum();
        by_category
            .entry(point.category.clone())
            .and_modify(|v| *v += sum)
            .or_insert(sum);
    }

    assert_eq!(by_category.get("A"), Some(&330));
    assert_eq!(by_category.get("B"), Some(&20));

    println!("✓ Exercise 8: Complex iterator chains");
}

fn exercise_9_custom_patterns() {
    let a = vec![1, 2, 3];
    let b = vec![10, 20, 30];

    let alternating: Vec<_> = a
        .iter()
        .zip(b.iter())
        .flat_map(|(x, y)| vec![x, y])
        .copied()
        .collect();

    assert_eq!(alternating, vec![1, 10, 2, 20, 3, 30]);

    let data = vec![1, 2, 3, 4, 5];
    let pairs: Vec<_> = data.windows(2).map(|w| (w[0], w[1])).collect();

    assert_eq!(pairs, vec![(1, 2), (2, 3), (3, 4), (4, 5)]);

    let numbers = vec![1, 2, 3, 4, 5];
    let mut sum = 0;
    let running_sum: Vec<_> = numbers
        .iter()
        .map(|&x| {
            sum += x;
            sum
        })
        .collect();

    assert_eq!(running_sum, vec![1, 3, 6, 10, 15]);

    println!("✓ Exercise 9: Custom iteration patterns");
}

fn exercise_10_iterators_vs_loops() {
    let numbers: Vec<i32> = (1..=1000).collect();

    let mut result1 = Vec::new();
    for &n in &numbers {
        if n % 2 == 0 && n > 100 {
            result1.push(n * 3);
        }
    }

    let result2: Vec<_> = numbers
        .iter()
        .filter(|&&n| n % 2 == 0 && n > 100)
        .map(|&n| n * 3)
        .collect();

    assert_eq!(result1, result2);

    let sum1: i32 = result1.iter().sum();
    let sum2: i32 = result2.iter().sum();
    assert_eq!(sum1, sum2);

    println!("✓ Exercise 10: Iterators vs loops - identical results!");
}

fn main() {
    println!("=== Iterator Advanced Solutions ===\n");

    exercise_1_zip();
    exercise_2_chain();
    exercise_3_enumerate();
    exercise_4_flat_map();
    exercise_5_chunks_and_windows();
    exercise_6_peekable();
    exercise_7_multidimensional();
    exercise_8_complex_chains();
    exercise_9_custom_patterns();
    exercise_10_iterators_vs_loops();

    println!("\n✓ All advanced iterator solutions completed!");
}
