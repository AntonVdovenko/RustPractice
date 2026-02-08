// Exercise 04: HashMap<K, V> Operations
// Practice word frequency counting, grouping, and the entry API

use std::collections::HashMap;

// TODO 1: Count word frequencies in a sentence
// Return a HashMap<&str, usize> with word -> count
fn count_words(sentence: &str) -> HashMap<&str, usize> {
    todo!("Split sentence, iterate, use entry API to count occurrences")
}

// TODO 2: Build a frequency map from a Vec of integers
// Return HashMap<i32, usize>
fn count_integers(numbers: &[i32]) -> HashMap<i32, usize> {
    todo!("Iterate numbers, count occurrences using entry API")
}

// TODO 3: Group names by their first character
// Return HashMap<char, Vec<String>>
fn group_by_first_char(names: &[&str]) -> HashMap<char, Vec<String>> {
    todo!("For each name, group by first char, collect into Vec")
}

// TODO 4: Create a map from Vec of (key, value) pairs
// Handle duplicate keys by summing their values
fn from_pairs_sum_duplicates(pairs: &[(String, i32)]) -> HashMap<String, i32> {
    todo!("Iterate pairs, use entry().and_modify().or_insert() to accumulate")
}

// TODO 5: Find all keys that map to a given value
fn find_keys_with_value(map: &HashMap<String, i32>, target: i32) -> Vec<String> {
    todo!("Iterate map, collect keys where value == target")
}

// TODO 6: Invert a HashMap (swap keys and values)
// Assume no duplicate values (would lose data if inverted)
fn invert_map(map: &HashMap<String, i32>) -> HashMap<i32, String> {
    todo!("Iterate map, swap key and value, collect into new HashMap")
}

// TODO 7: Merge two HashMaps
// If a key exists in both, sum the values
fn merge_maps(
    map1: &HashMap<String, i32>,
    map2: &HashMap<String, i32>,
) -> HashMap<String, i32> {
    todo!("Start with map1, iterate map2, add/accumulate values")
}

// TODO 8: Filter a HashMap, keeping only entries where value > threshold
fn filter_by_value(
    map: &HashMap<String, i32>,
    threshold: i32,
) -> HashMap<String, i32> {
    todo!("Iterate map, collect entries where value > threshold")
}

// TODO 9: Create a histogram of character frequencies in a string
// Return HashMap<char, usize>
fn char_frequency(text: &str) -> HashMap<char, usize> {
    todo!("Iterate chars, use entry API to count")
}

// TODO 10: Group students by grade level
// Input: Vec of (name: String, grade: i32, subject: String)
// Output: HashMap<i32, Vec<String>> (grade -> list of student names)
fn group_students_by_grade(
    students: &[(String, i32, String)],
) -> HashMap<i32, Vec<String>> {
    todo!("Iterate students, group by grade using entry API")
}

// TODO 11: Find the most frequent word
fn most_frequent_word(sentence: &str) -> Option<(&str, usize)> {
    let freq = count_words(sentence);
    todo!("Find the entry with max value, return (word, count)")
}

// TODO 12: Check if two HashMaps have the same keys (values don't matter)
fn same_keys(map1: &HashMap<String, i32>, map2: &HashMap<String, i32>) -> bool {
    todo!("Check if map1.keys() == map2.keys()")
}

// TODO 13: Bonus - Create a histogram of word lengths
// Return HashMap<usize, usize> (length -> count of words with that length)
fn word_length_histogram(sentence: &str) -> HashMap<usize, usize> {
    todo!("Split sentence, count word lengths")
}

// TODO 14: Bonus - Top N most frequent words
// Return Vec of (word, count) sorted by count descending
fn top_n_words(sentence: &str, n: usize) -> Vec<(&str, usize)> {
    let mut freq: Vec<_> = count_words(sentence).into_iter().collect();
    todo!("Sort by count descending, take top n, return Vec")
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
