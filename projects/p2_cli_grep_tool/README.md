# Project 2: Mini Grep

## Overview
Build a simplified `grep` command-line tool that searches for a pattern in a file and prints matching lines. This project teaches how to work with command-line arguments, file I/O, and error handling.

## What You'll Learn
- **Command-Line Arguments** — Using `std::env::args()` to parse CLI inputs
- **File I/O** — Reading files with `std::fs::read_to_string()`
- **Error Handling** — Using `Result<T, E>` and propagating errors with `?`
- **String Methods** — Pattern matching with `.contains()`, `.lines()`, `.trim()`
- **Iterators** — Using `.enumerate()` and `.filter()` for efficient processing
- **Structs and impl** — Organizing configuration and search logic
- **Match Expressions** — Handling error cases gracefully

## Project Requirements
1. Accept command-line arguments: `prog PATTERN FILE`
2. Read the file contents
3. Search each line for the pattern (case-sensitive)
4. Print matching lines with line numbers (1-indexed)
5. Handle file not found errors gracefully
6. Support case-insensitive flag: `prog PATTERN FILE --case-insensitive`
7. Return meaningful error messages

## Hints
- Use a struct to hold configuration (pattern, filename, case_insensitive)
- Use `std::env::args().collect::<Vec<String>>()` to get arguments
- Use `std::fs::read_to_string()` for file reading
- Split file into lines with `.lines()`
- Use `.enumerate()` to get line numbers (remember to add 1 for human-readable output)
- Use `.filter()` to find matching lines
- For case-insensitive search, use `.to_lowercase()` on both pattern and line

## Example Usage
```bash
# Find "error" in app.log
./minigrep error app.log
# Output:
# 42:   Error: connection timeout
# 157:  error code 500
# 203:  ERROR: Unexpected value

# Case-insensitive search
./minigrep error app.log --case-insensitive
# (would also match "ERROR", "Error", etc.)
```

## File Structure
```
starter.rs       # Your implementation
solution.rs      # Reference solution
test.txt         # Sample file for testing
```

## Testing Your Solution
Create a test file:
```bash
cat > test.txt << 'EOF'
Hello, world!
This is a test file.
We are searching for patterns.
Pattern matching is powerful.
hello in lowercase
EOF
```

Then test:
```bash
rustc starter.rs -o minigrep
./minigrep pattern test.txt
./minigrep hello test.txt --case-insensitive
```

## Challenges
- Add support for regex patterns (without external crates!)
- Add `--invert-match` flag to show non-matching lines
- Add line range support: `prog PATTERN FILE --lines 10-20`
- Cache results to avoid re-reading file

## Next Steps
This is the foundation of the Rust book's project. Consider:
- Adding more flags (`--count`, `--max-count N`)
- Color-coding the matched pattern in output
- Reading from stdin if no file is provided
