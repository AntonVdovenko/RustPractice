// Solution 05: Data Pipeline

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
struct DataPoint {
    name: String,
    score: f64,
}

#[derive(Debug)]
struct ParseError {
    line_number: usize,
    reason: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Line {}: {}", self.line_number, self.reason)
    }
}

impl std::error::Error for ParseError {}

fn parse_line(line: &str, line_number: usize) -> Result<DataPoint, ParseError> {
    let parts: Vec<&str> = line.split(',').collect();

    if parts.len() != 2 {
        return Err(ParseError {
            line_number,
            reason: format!("Expected 2 fields, got {}", parts.len()),
        });
    }

    let name = parts[0].trim().to_string();
    let score = parts[1].trim().parse::<f64>().map_err(|e| ParseError {
        line_number,
        reason: format!("Invalid score: {}", e),
    })?;

    if score < 0.0 || score > 100.0 {
        return Err(ParseError {
            line_number,
            reason: format!("Score {} outside valid range 0.0-100.0", score),
        });
    }

    Ok(DataPoint { name, score })
}

fn parse_data(lines: &[&str]) -> Result<Vec<DataPoint>, ParseError> {
    lines
        .iter()
        .enumerate()
        .map(|(idx, line)| parse_line(line, idx + 1))
        .collect()
}

#[derive(Debug, Clone)]
struct Statistics {
    count: usize,
    sum: f64,
    mean: f64,
    min: f64,
    max: f64,
}

fn compute_stats(scores: &[f64]) -> Result<Statistics, String> {
    if scores.is_empty() {
        return Err("Cannot compute statistics on empty slice".to_string());
    }

    let count = scores.len();
    let sum: f64 = scores.iter().sum();
    let mean = sum / count as f64;
    let min = scores
        .iter()
        .cloned()
        .fold(f64::INFINITY, f64::min);
    let max = scores
        .iter()
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);

    Ok(Statistics {
        count,
        sum,
        mean,
        min,
        max,
    })
}

fn stats_per_name(data: &[DataPoint]) -> Result<HashMap<String, Statistics>, String> {
    let mut groups: HashMap<String, Vec<f64>> = HashMap::new();

    for dp in data {
        groups
            .entry(dp.name.clone())
            .or_insert_with(Vec::new)
            .push(dp.score);
    }

    let mut result = HashMap::new();
    for (name, scores) in groups {
        result.insert(name, compute_stats(&scores)?);
    }

    Ok(result)
}

fn filter_by_score(data: &[DataPoint], threshold: f64) -> Vec<DataPoint> {
    data
        .iter()
        .filter(|dp| dp.score >= threshold)
        .cloned()
        .collect()
}

fn top_n(data: &[DataPoint], n: usize) -> Vec<DataPoint> {
    let mut sorted = data.to_vec();
    sorted.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    sorted.into_iter().take(n).collect()
}

fn count_per_name(data: &[DataPoint]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for dp in data {
        *counts.entry(dp.name.clone()).or_insert(0) += 1;
    }

    counts
}

struct Report {
    total_count: usize,
    unique_names: usize,
    overall_stats: Statistics,
    stats_per_name: HashMap<String, Statistics>,
    top_scores: Vec<(String, f64)>,
}

fn generate_report(data: &[DataPoint]) -> Result<Report, String> {
    let total_count = data.len();
    let unique_names = count_per_name(data).len();

    let scores: Vec<f64> = data.iter().map(|dp| dp.score).collect();
    let overall_stats = compute_stats(&scores)?;

    let stats_per_name = stats_per_name(data)?;

    let top_scores: Vec<(String, f64)> = data
        .iter()
        .map(|dp| (dp.name.clone(), dp.score))
        .collect::<Vec<_>>()
        .into_iter()
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .into_iter()
        .take(5)
        .collect();

    // Better approach for top 5 unique
    let mut top_scores = data
        .iter()
        .map(|dp| (dp.name.clone(), dp.score))
        .collect::<Vec<_>>();
    top_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    top_scores.dedup_by(|a, b| a.0 == b.0);
    top_scores.truncate(5);

    Ok(Report {
        total_count,
        unique_names,
        overall_stats,
        stats_per_name,
        top_scores,
    })
}

fn format_report(report: &Report) -> String {
    let mut output = String::new();

    output.push_str(&format!("Total Records: {}\n", report.total_count));
    output.push_str(&format!("Unique Names: {}\n\n", report.unique_names));

    output.push_str("=== Overall Statistics ===\n");
    output.push_str(&format!(
        "Mean Score: {:.2}\n",
        report.overall_stats.mean
    ));
    output.push_str(&format!(
        "Min Score: {:.2}\n",
        report.overall_stats.min
    ));
    output.push_str(&format!(
        "Max Score: {:.2}\n",
        report.overall_stats.max
    ));
    output.push_str(&format!(
        "Sum: {:.2}\n\n",
        report.overall_stats.sum
    ));

    output.push_str("=== Per-Name Statistics ===\n");
    let mut names: Vec<_> = report.stats_per_name.keys().collect();
    names.sort();
    for name in names {
        let stats = &report.stats_per_name[name];
        output.push_str(&format!(
            "{}: mean={:.2}, min={:.2}, max={:.2}, count={}\n",
            name, stats.mean, stats.min, stats.max, stats.count
        ));
    }

    output.push_str("\n=== Top 5 Scores ===\n");
    for (i, (name, score)) in report.top_scores.iter().enumerate() {
        output.push_str(&format!("{}. {}: {:.1}\n", i + 1, name, score));
    }

    output
}

fn main() {
    println!("=== Exercise 05: Data Pipeline ===\n");

    let raw_data = vec![
        "Alice,92.5",
        "Bob,78.0",
        "Alice,88.5",
        "Charlie,95.0",
        "Bob,81.5",
        "Diana,76.0",
        "Charlie,93.5",
        "Alice,90.0",
        "Eve,88.0",
        "Bob,79.5",
    ];

    println!("Raw data:\n{:?}\n", raw_data);

    match parse_data(&raw_data) {
        Ok(data) => {
            println!("Successfully parsed {} data points\n", data.len());

            match compute_stats(&data.iter().map(|d| d.score).collect::<Vec<_>>()) {
                Ok(stats) => {
                    println!("Overall Statistics:");
                    println!("  Count: {}", stats.count);
                    println!("  Mean: {:.2}", stats.mean);
                    println!("  Min: {:.2}", stats.min);
                    println!("  Max: {:.2}\n", stats.max);
                }
                Err(e) => println!("Error computing stats: {}\n", e),
            }

            let high_performers = filter_by_score(&data, 85.0);
            println!("High performers (>= 85.0): {} students", high_performers.len());
            for dp in &high_performers {
                println!("  {}: {:.1}", dp.name, dp.score);
            }
            println!();

            println!("Top 5 scores:");
            for dp in top_n(&data, 5) {
                println!("  {}: {:.1}", dp.name, dp.score);
            }
            println!();

            println!("Statistics per name:");
            if let Ok(per_name_stats) = stats_per_name(&data) {
                for (name, stats) in per_name_stats {
                    println!(
                        "  {}: mean={:.2}, min={:.2}, max={:.2}, count={}",
                        name, stats.mean, stats.min, stats.max, stats.count
                    );
                }
            }
            println!();

            match generate_report(&data) {
                Ok(report) => {
                    println!("=== FULL REPORT ===\n{}", format_report(&report));
                }
                Err(e) => println!("Error generating report: {}", e),
            }
        }
        Err(e) => {
            println!("Error parsing data: {}", e);
        }
    }

    println!("\n=== Testing Error Handling ===\n");

    let invalid_data = vec![
        "Alice,92.5",
        "Bob,invalid",
        "Charlie,95.0",
    ];

    match parse_data(&invalid_data) {
        Ok(_) => println!("Unexpectedly succeeded!"),
        Err(e) => println!("Correctly caught error: {}", e),
    }
}
