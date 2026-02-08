use std::env;
use std::fs;
use std::process;
use std::error::Error;

struct Config {
    query: String,
    filename: String,
    case_insensitive: bool,
}

impl Config {
    fn new(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments: usage: prog PATTERN FILE [--case-insensitive]");
        }

        let query = args[1].clone();
        let filename = args[2].clone();

        let case_insensitive = args.iter().any(|arg| {
            arg == "--case-insensitive" || arg == "-i"
        });

        Ok(Config {
            query,
            filename,
            case_insensitive,
        })
    }
}

fn search(query: &str, contents: &str) -> Vec<(usize, String)> {
    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(query))
        .map(|(index, line)| (index + 1, line.to_string()))
        .collect()
}

fn search_case_insensitive(query: &str, contents: &str) -> Vec<(usize, String)> {
    let query = query.to_lowercase();
    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| line.to_lowercase().contains(&query))
        .map(|(index, line)| (index + 1, line.to_string()))
        .collect()
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.filename)?;

    let results = if config.case_insensitive {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    if results.is_empty() {
        println!("No matches found for '{}'", config.query);
    } else {
        for (line_num, line) in results {
            println!("{}:{}", line_num, line);
        }
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = match Config::new(&args) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Application error: {}", err);
            process::exit(1);
        }
    };

    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec![(2, "safe, fast, productive.".to_string())], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec![(1, "Rust:".to_string()), (4, "Trust me.".to_string())],
            search_case_insensitive(query, contents)
        );
    }
}
