// Solution 04: HashMap<K, V> Operations

use std::collections::HashMap;

fn count_words(sentence: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();

    for word in sentence.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    counts
}

fn count_integers(numbers: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();

    for &num in numbers {
        *counts.entry(num).or_insert(0) += 1;
    }

    counts
}

fn group_by_first_char(names: &[&str]) -> HashMap<char, Vec<String>> {
    let mut groups = HashMap::new();

    for name in names {
        if let Some(first_char) = name.chars().next() {
            groups
                .entry(first_char)
                .or_insert_with(Vec::new)
                .push(name.to_string());
        }
    }

    groups
}

fn from_pairs_sum_duplicates(pairs: &[(String, i32)]) -> HashMap<String, i32> {
    let mut map = HashMap::new();

    for (key, value) in pairs {
        *map.entry(key.clone()).or_insert(0) += value;
    }

    map
}

fn find_keys_with_value(map: &HashMap<String, i32>, target: i32) -> Vec<String> {
    map
        .iter()
        .filter(|(_, &v)| v == target)
        .map(|(k, _)| k.clone())
        .collect()
}

fn invert_map(map: &HashMap<String, i32>) -> HashMap<i32, String> {
    map
        .iter()
        .map(|(k, v)| (v.clone(), k.clone()))
        .collect()
}

fn merge_maps(
    map1: &HashMap<String, i32>,
    map2: &HashMap<String, i32>,
) -> HashMap<String, i32> {
    let mut result = map1.clone();

    for (key, value) in map2 {
        *result.entry(key.clone()).or_insert(0) += value;
    }

    result
}

fn filter_by_value(
    map: &HashMap<String, i32>,
    threshold: i32,
) -> HashMap<String, i32> {
    map
        .iter()
        .filter(|(_, &v)| v > threshold)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn char_frequency(text: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();

    for ch in text.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }

    counts
}

fn group_students_by_grade(
    students: &[(String, i32, String)],
) -> HashMap<i32, Vec<String>> {
    let mut groups = HashMap::new();

    for (name, grade, _) in students {
        groups
            .entry(*grade)
            .or_insert_with(Vec::new)
            .push(name.clone());
    }

    groups
}

fn most_frequent_word(sentence: &str) -> Option<(&str, usize)> {
    let freq = count_words(sentence);
    freq
        .into_iter()
        .max_by_key(|(_, count)| *count)
}

fn same_keys(map1: &HashMap<String, i32>, map2: &HashMap<String, i32>) -> bool {
    if map1.len() != map2.len() {
        return false;
    }

    map1.keys().all(|key| map2.contains_key(key))
}

fn word_length_histogram(sentence: &str) -> HashMap<usize, usize> {
    let mut histogram = HashMap::new();

    for word in sentence.split_whitespace() {
        *histogram.entry(word.len()).or_insert(0) += 1;
    }

    histogram
}

fn top_n_words(sentence: &str, n: usize) -> Vec<(&str, usize)> {
    let mut freq: Vec<_> = count_words(sentence).into_iter().collect();
    freq.sort_by(|a, b| b.1.cmp(&a.1));
    freq.into_iter().take(n).collect()
}

fn main() {
    println!("=== Exercise 04: HashMap<K, V> ===\n");

    let sentence = "the quick brown fox jumps over the lazy dog the fox";
    println!("Sentence: {}", sentence);
    println!("Word frequencies: {:?}\n", count_words(sentence));

    let numbers = vec![1, 2, 1, 3, 2, 1, 4, 3];
    println!("Numbers: {:?}", numbers);
    println!("Integer frequencies: {:?}\n", count_integers(&numbers));

    let names = vec!["Alice", "Adam", "Bob", "Bella", "Charlie"];
    println!("Names: {:?}", names);
    println!("Grouped by first char: {:?}\n", group_by_first_char(&names));

    let pairs = vec![
        ("a".to_string(), 10),
        ("b".to_string(), 20),
        ("a".to_string(), 5),
    ];
    println!("Pairs: {:?}", pairs);
    println!("Sum duplicates: {:?}\n", from_pairs_sum_duplicates(&pairs));

    let mut map = HashMap::new();
    map.insert("alice".to_string(), 95);
    map.insert("bob".to_string(), 87);
    map.insert("charlie".to_string(), 95);
    println!("Original map: {:?}", map);
    println!("Keys with value 95: {:?}", find_keys_with_value(&map, 95));
    println!("Inverted: {:?}\n", invert_map(&map));

    let mut map1 = HashMap::new();
    map1.insert("a".to_string(), 10);
    map1.insert("b".to_string(), 20);

    let mut map2 = HashMap::new();
    map2.insert("b".to_string(), 5);
    map2.insert("c".to_string(), 15);

    println!("Map1: {:?}", map1);
    println!("Map2: {:?}", map2);
    println!("Merged (sum duplicates): {:?}\n", merge_maps(&map1, &map2));

    println!("Filtered (> 20): {:?}\n", filter_by_value(&map1, 20));

    let text = "hello world";
    println!("Text: {}", text);
    println!("Character frequencies: {:?}\n", char_frequency(text));

    println!("Most frequent word: {:?}", most_frequent_word(sentence));
    println!("Top 3 words: {:?}\n", top_n_words(sentence, 3));

    println!("Word length histogram: {:?}", word_length_histogram(sentence));
}
