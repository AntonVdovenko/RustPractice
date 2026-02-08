// Exercise 05: Data Pipeline - A Mini ML Data Processing Project
//
// Build a complete data pipeline relevant to ML engineering:
// 1. Parse CSV-like data (name,score pairs)
// 2. Handle parsing errors gracefully
// 3. Compute statistics
// 4. Group and aggregate data
// 5. Generate a report
//
// This simulates real data processing workflows you'd encounter in ML work

use std::collections::HashMap;

// ============================================================================
// PART 1: Data structures and parsing
// ============================================================================

#[derive(Debug, Clone)]
struct DataPoint {
    name: String,
    score: f64,
}

// TODO 1: Create a custom error type for the pipeline
// Should include the line number and error reason for debugging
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

// TODO 2: Parse a single line "name,score"
// Return ParseError if format is invalid or score is not a valid f64
fn parse_line(line: &str, line_number: usize) -> Result<DataPoint, ParseError> {
    todo!("Split by comma, validate format, parse score, return DataPoint or ParseError")
}

// TODO 3: Parse all lines into DataPoints
// If ANY line fails, return immediately with that error
// This uses ? operator for early return
fn parse_data(lines: &[&str]) -> Result<Vec<DataPoint>, ParseError> {
    todo!("Iterate lines with enumerate, call parse_line, collect results")
}

// ============================================================================
// PART 2: Statistics computation
// ============================================================================

#[derive(Debug, Clone)]
struct Statistics {
    count: usize,
    sum: f64,
    mean: f64,
    min: f64,
    max: f64,
}

// TODO 4: Compute statistics for a slice of scores
fn compute_stats(scores: &[f64]) -> Result<Statistics, String> {
    todo!(
        "Check if empty, compute count/sum/mean/min/max, return Statistics"
    )
}

// TODO 5: Compute statistics per name
// Return HashMap<String, Statistics>
fn stats_per_name(data: &[DataPoint]) -> Result<HashMap<String, Statistics>, String> {
    todo!(
        "Group data by name, compute stats for each group, return HashMap"
    )
}

// ============================================================================
// PART 3: Data filtering and transformation
// ============================================================================

// TODO 6: Filter data points with score >= threshold
fn filter_by_score(data: &[DataPoint], threshold: f64) -> Vec<DataPoint> {
    todo!("Filter data where score >= threshold, clone results")
}

// TODO 7: Get top N data points by score (descending)
fn top_n(data: &[DataPoint], n: usize) -> Vec<DataPoint> {
    todo!("Sort by score descending, take first n, clone results")
}

// TODO 8: Count data points per name
fn count_per_name(data: &[DataPoint]) -> HashMap<String, usize> {
    todo!("Use entry API to count occurrences of each name")
}

// ============================================================================
// PART 4: Reporting
// ============================================================================

struct Report {
    total_count: usize,
    unique_names: usize,
    overall_stats: Statistics,
    stats_per_name: HashMap<String, Statistics>,
    top_scores: Vec<(String, f64)>,
}

// TODO 9: Generate a complete report
// - Count total data points
// - Count unique names
// - Compute overall statistics
// - Compute per-name statistics
// - Extract top 5 scores
fn generate_report(data: &[DataPoint]) -> Result<Report, String> {
    todo!(
        "Compute all fields, return Report or error if stats computation fails"
    )
}

// TODO 10: Format report as a readable string
fn format_report(report: &Report) -> String {
    todo!(
        "Create a multi-line summary with all stats, counts, and top scores"
    )
}

// ============================================================================
// MAIN PIPELINE
// ============================================================================

fn main() {
    println!("=== Exercise 05: Data Pipeline ===\n");

    // Sample data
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

    // Parse
    match parse_data(&raw_data) {
        Ok(data) => {
            println!("Successfully parsed {} data points\n", data.len());

            // Compute statistics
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

            // Filter high performers
            let high_performers = filter_by_score(&data, 85.0);
            println!("High performers (>= 85.0): {} students", high_performers.len());
            for dp in &high_performers {
                println!("  {}: {:.1}", dp.name, dp.score);
            }
            println!();

            // Top scores
            println!("Top 5 scores:");
            for dp in top_n(&data, 5) {
                println!("  {}: {:.1}", dp.name, dp.score);
            }
            println!();

            // Per-name statistics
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

            // Generate and display full report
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

    // Test error handling with invalid data
    println!("\n=== Testing Error Handling ===\n");

    let invalid_data = vec![
        "Alice,92.5",
        "Bob,invalid",  // This should cause an error
        "Charlie,95.0",
    ];

    match parse_data(&invalid_data) {
        Ok(_) => println!("Unexpectedly succeeded!"),
        Err(e) => println!("Correctly caught error: {}", e),
    }
}
