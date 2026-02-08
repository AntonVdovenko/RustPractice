// Exercise 03: Vec<T> Operations
// Practice filtering, mapping, collecting, sorting, and deduplication

// TODO 1: Filter scores >= 70 and collect into a new Vec
fn filter_passing(scores: &[i32]) -> Vec<i32> {
    todo!("Filter scores >= 70 using .iter().filter().collect()")
}

// TODO 2: Double all scores and collect
fn double_scores(scores: &[i32]) -> Vec<i32> {
    todo!("Map each score * 2 using .iter().map().collect()")
}

// TODO 3: Filter and map combined: keep scores >= 70 and double them
fn double_passing_scores(scores: &[i32]) -> Vec<i32> {
    todo!("Chain filter and map operations")
}

// TODO 4: Convert scores to percentages (score / 100.0) as f64
fn scores_to_percentages(scores: &[i32]) -> Vec<f64> {
    todo!("Map each score to score / 100.0")
}

// TODO 5: Sum all scores
fn sum_scores(scores: &[i32]) -> i32 {
    todo!("Use .iter().sum()")
}

// TODO 6: Find the maximum score (return Option)
fn max_score(scores: &[i32]) -> Option<i32> {
    todo!("Use .iter().max() and copy the value")
}

// TODO 7: Sort a Vec in ascending order (mutate in place)
fn sort_ascending(scores: &mut Vec<i32>) {
    todo!("Use .sort()")
}

// TODO 8: Sort in descending order (mutate in place)
fn sort_descending(scores: &mut Vec<i32>) {
    todo!("Use .sort_by() with reverse comparison")
}

// TODO 9: Remove duplicates (mutation approach)
// Note: dedup requires the Vec to be sorted first
fn deduplicate(scores: &mut Vec<i32>) {
    todo!("Sort then use .dedup()")
}

// TODO 10: Count occurrences of each score
// Return a Vec of (score, count) tuples, sorted by score
fn count_occurrences(scores: &[i32]) -> Vec<(i32, usize)> {
    todo!("Create counts - suggestion: sort, then iterate and count consecutive")
}

// TODO 11: Filter names that contain a substring, case-insensitive
fn filter_names(names: &[&str], substring: &str) -> Vec<String> {
    todo!("Filter names containing substring (case-insensitive) and convert to String")
}

// TODO 12: Collect all words from a sentence
fn words_from_sentence(sentence: &str) -> Vec<&str> {
    todo!("Use .split() and .collect()")
}

// TODO 13: Find the longest string
fn longest_string(strings: &[&str]) -> Option<&str> {
    todo!("Use .iter().max_by_key()")
}

// TODO 14: Convert strings to integers, keeping only valid ones
fn parse_integers(strings: &[&str]) -> Vec<i32> {
    todo!("Use .iter().filter_map() to parse and keep only Ok values")
}

// TODO 15: Bonus - Flatten a Vec of Vec<T>
fn flatten(vecs: &[Vec<i32>]) -> Vec<i32> {
    todo!("Use .iter().flatten().copied().collect()")
}

fn main() {
    println!("=== Exercise 03: Vec<T> Operations ===\n");

    let scores = vec![45, 87, 92, 60, 78, 34, 88];

    println!("Original scores: {:?}", scores);
    println!("Passing (>= 70): {:?}", filter_passing(&scores));
    println!("Doubled: {:?}", double_scores(&scores));
    println!("Doubled passing: {:?}", double_passing_scores(&scores));
    println!("Sum: {}", sum_scores(&scores));
    println!("Max: {:?}", max_score(&scores));
    println!("As percentages: {:?}", scores_to_percentages(&scores));

    let mut sorted = scores.clone();
    sort_ascending(&mut sorted);
    println!("Sorted ascending: {:?}", sorted);

    let mut sorted = scores.clone();
    sort_descending(&mut sorted);
    println!("Sorted descending: {:?}", sorted);

    let mut duped = vec![1, 2, 2, 3, 3, 3, 1];
    deduplicate(&mut duped);
    println!("After dedup: {:?}", duped);

    let duped = vec![5, 2, 2, 5, 3, 3, 3];
    println!("Occurrences: {:?}", count_occurrences(&duped));

    let names = vec!["Alice", "Bob", "Charlie", "Alice", "Diana"];
    println!("\nFiltering names with 'ia': {:?}", filter_names(&names, "ia"));

    let sentence = "hello world from rust";
    println!("Words: {:?}", words_from_sentence(sentence));

    let strings = vec!["hi", "hello", "hi again", "rust"];
    println!("Longest: {:?}", longest_string(&strings));

    let strings = vec!["10", "20", "invalid", "30"];
    println!("Parsed integers: {:?}", parse_integers(&strings));

    let vecs = vec![vec![1, 2], vec![3, 4], vec![5]];
    println!("Flattened: {:?}", flatten(&vecs));
}
