use std::env;
use std::fs;
use std::process;

// TODO: Create a Config struct to hold:
// - query: String (the pattern to search for)
// - filename: String (the file to search in)
// - case_insensitive: bool (whether to ignore case)
struct Config {
    // TODO: Add fields
}

impl Config {
    // TODO: Implement a new() method that parses command-line arguments
    // Function signature: fn new(args: &[String]) -> Result<Config, &'static str>
    // Requirements:
    // - args[0] is the program name (skip it)
    // - args[1] is the query pattern
    // - args[2] is the filename
    // - Check if "--case-insensitive" or "-i" is in args
    // - Return Err with descriptive message if not enough arguments
    fn new(args: &[String]) -> Result<Config, &'static str> {
        todo!()
    }
}

// TODO: Create a search() function
// Function signature: fn search(query: &str, contents: &str) -> Vec<(usize, String)>
// Requirements:
// - Takes a query pattern and file contents
// - Returns a Vec of (line_number, line_content) tuples
// - line_number should be 1-indexed
// - Use .lines() and .enumerate() to iterate
// - Use .contains() to find matches
fn search(query: &str, contents: &str) -> Vec<(usize, String)> {
    todo!()
}

// TODO: Create a search_case_insensitive() function
// Function signature: fn search_case_insensitive(query: &str, contents: &str) -> Vec<(usize, String)>
// Requirements:
// - Same as search() but case-insensitive
// - Convert query and line to lowercase for comparison
// - But return the original line content (not lowercased)
fn search_case_insensitive(query: &str, contents: &str) -> Vec<(usize, String)> {
    todo!()
}

// TODO: Create a run() function
// Function signature: fn run(config: Config) -> Result<(), Box<dyn std::error::Error>>
// Requirements:
// - Read the file using std::fs::read_to_string(&config.filename)
// - Call the appropriate search function based on config.case_insensitive
// - Print results in format: "LINE_NUMBER:line content"
// - Use ? operator for error propagation
fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    todo!()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // TODO: Parse config from arguments
    let config = match Config::new(&args) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Application error: {}", err);
            process::exit(1);
        }
    };

    // TODO: Run the search
    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}
