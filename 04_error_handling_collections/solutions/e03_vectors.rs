// Solution 03: Vec<T> Operations

fn filter_passing(scores: &[i32]) -> Vec<i32> {
    scores
        .iter()
        .filter(|&&score| score >= 70)
        .copied()
        .collect()
}

fn double_scores(scores: &[i32]) -> Vec<i32> {
    scores
        .iter()
        .map(|s| s * 2)
        .collect()
}

fn double_passing_scores(scores: &[i32]) -> Vec<i32> {
    scores
        .iter()
        .filter(|&&score| score >= 70)
        .map(|s| s * 2)
        .collect()
}

fn scores_to_percentages(scores: &[i32]) -> Vec<f64> {
    scores
        .iter()
        .map(|s| *s as f64 / 100.0)
        .collect()
}

fn sum_scores(scores: &[i32]) -> i32 {
    scores.iter().sum()
}

fn max_score(scores: &[i32]) -> Option<i32> {
    scores.iter().max().copied()
}

fn sort_ascending(scores: &mut Vec<i32>) {
    scores.sort();
}

fn sort_descending(scores: &mut Vec<i32>) {
    scores.sort_by(|a, b| b.cmp(a));
}

fn deduplicate(scores: &mut Vec<i32>) {
    scores.sort();
    scores.dedup();
}

fn count_occurrences(scores: &[i32]) -> Vec<(i32, usize)> {
    let mut sorted = scores.to_vec();
    sorted.sort();

    let mut result = Vec::new();
    if sorted.is_empty() {
        return result;
    }

    let mut current = sorted[0];
    let mut count = 1;

    for &score in &sorted[1..] {
        if score == current {
            count += 1;
        } else {
            result.push((current, count));
            current = score;
            count = 1;
        }
    }
    result.push((current, count));
    result
}

fn filter_names(names: &[&str], substring: &str) -> Vec<String> {
    names
        .iter()
        .filter(|name| name.to_lowercase().contains(&substring.to_lowercase()))
        .map(|s| s.to_string())
        .collect()
}

fn words_from_sentence(sentence: &str) -> Vec<&str> {
    sentence.split_whitespace().collect()
}

fn longest_string(strings: &[&str]) -> Option<&str> {
    strings.iter().max_by_key(|s| s.len()).copied()
}

fn parse_integers(strings: &[&str]) -> Vec<i32> {
    strings
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect()
}

fn flatten(vecs: &[Vec<i32>]) -> Vec<i32> {
    vecs
        .iter()
        .flatten()
        .copied()
        .collect()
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
