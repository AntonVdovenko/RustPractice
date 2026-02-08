/// Solution 04: Lifetimes
///
/// Complete solution demonstrating lifetime annotations,
/// structs with references, and practical lifetime usage.

// Generic function that returns the longer of two strings
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Function that returns the shorter of two strings
fn shortest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() < y.len() {
        x
    } else {
        y
    }
}

// Struct that holds a reference - requires lifetime parameter
struct TextRef<'a> {
    text: &'a str,
}

impl<'a> TextRef<'a> {
    fn new(text: &'a str) -> Self {
        TextRef { text }
    }

    fn as_str(&self) -> &str {
        self.text
    }

    fn word_count(&self) -> usize {
        self.text.split_whitespace().count()
    }

    fn longest_word(&self) -> &str {
        self.text
            .split_whitespace()
            .max_by_key(|w| w.len())
            .unwrap_or("")
    }

    fn first_word(&self) -> &str {
        first_word(self.text)
    }
}

// Cached result that holds a reference to a query
struct CachedResult<'a, T> {
    value: T,
    query: &'a str,
}

impl<'a, T> CachedResult<'a, T> {
    fn new(query: &'a str, value: T) -> Self {
        CachedResult { query, value }
    }
}

// Function that finds the first word in a string
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// Tokenizer that returns references tied to the source string
struct Tokenizer<'a> {
    text: &'a str,
    position: usize,
}

impl<'a> Tokenizer<'a> {
    fn new(text: &'a str) -> Self {
        Tokenizer { text, position: 0 }
    }

    fn next_token(&mut self) -> Option<&'a str> {
        let rest = &self.text[self.position..];

        // Skip whitespace
        let trimmed = rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }

        let token_end = trimmed.find(|c: char| c.is_whitespace()).unwrap_or(trimmed.len());
        let token = &trimmed[0..token_end];

        self.position += rest.len() - trimmed.len() + token_end;

        Some(token)
    }
}

fn main() {
    println!("=== Lifetime Basics ===");
    let s1 = String::from("hello world");
    let s2 = "rust";

    let result = longest(s1.as_str(), s2);
    println!("Longest: {}", result);

    let result = shortest(s1.as_str(), s2);
    println!("Shortest: {}", result);

    println!("\n=== Struct with Lifetime ===");
    let text = String::from("The quick brown fox jumps over the lazy dog");
    let text_ref = TextRef::new(&text);
    println!("Text: {}", text_ref.as_str());
    println!("Word count: {}", text_ref.word_count());
    println!("Longest word: {}", text_ref.longest_word());
    println!("First word: {}", text_ref.first_word());

    println!("\n=== First Word Function ===");
    let sentence = "Hello world from Rust";
    let word = first_word(sentence);
    println!("First word: {}", word);

    let word = first_word("NoSpaces");
    println!("First word (no space): {}", word);

    println!("\n=== CachedResult ===");
    let query = String::from("rust");
    let cached = CachedResult::new(&query, 42);
    println!("Query: {}, Result: {}", cached.query, cached.value);

    let cached_str = CachedResult::new("programming", "Rust is great!");
    println!("Query: {}, Result: {}", cached_str.query, cached_str.value);

    println!("\n=== Static References ===");
    let static_str: &'static str = "I live forever";
    println!("Static: {}", static_str);

    let name: &'static str = "Rustacean";
    println!("Name: {}", name);

    println!("\n=== Tokenizer ===");
    let text = "hello world from rust programming";
    let mut tokenizer = Tokenizer::new(text);

    println!("Tokens:");
    while let Some(token) = tokenizer.next_token() {
        println!("  {}", token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("a", "bb"), "bb");
        assert_eq!(longest("rust", "programming"), "programming");
    }

    #[test]
    fn test_shortest() {
        assert_eq!(shortest("hello", "hi"), "hi");
        assert_eq!(shortest("a", "bb"), "a");
        assert_eq!(shortest("rust", "programming"), "rust");
    }

    #[test]
    fn test_text_ref_basic() {
        let text = "hello world rust programming";
        let text_ref = TextRef::new(text);
        assert_eq!(text_ref.as_str(), text);
    }

    #[test]
    fn test_text_ref_word_count() {
        let text = "hello world rust programming";
        let text_ref = TextRef::new(text);
        assert_eq!(text_ref.word_count(), 4);
    }

    #[test]
    fn test_text_ref_longest_word() {
        let text = "hello world rust programming";
        let text_ref = TextRef::new(text);
        assert_eq!(text_ref.longest_word(), "programming");
    }

    #[test]
    fn test_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("hello"), "hello");
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("   spaces"), "");
    }

    #[test]
    fn test_text_ref_first_word() {
        let text = "hello world rust";
        let text_ref = TextRef::new(text);
        assert_eq!(text_ref.first_word(), "hello");
    }

    #[test]
    fn test_cached_result_i32() {
        let query = String::from("test");
        let cached: CachedResult<i32> = CachedResult::new(&query, 100);
        assert_eq!(cached.value, 100);
        assert_eq!(cached.query, "test");
    }

    #[test]
    fn test_cached_result_string() {
        let query = "search";
        let cached: CachedResult<&str> = CachedResult::new(query, "result");
        assert_eq!(cached.query, "search");
        assert_eq!(cached.value, "result");
    }

    #[test]
    fn test_static_lifetime() {
        let s: &'static str = "forever";
        assert_eq!(s, "forever");

        let literal = "string literal";
        assert_eq!(literal, "string literal");
    }

    #[test]
    fn test_tokenizer() {
        let text = "hello world rust";
        let mut tokenizer = Tokenizer::new(text);

        assert_eq!(tokenizer.next_token(), Some("hello"));
        assert_eq!(tokenizer.next_token(), Some("world"));
        assert_eq!(tokenizer.next_token(), Some("rust"));
        assert_eq!(tokenizer.next_token(), None);
    }

    #[test]
    fn test_tokenizer_with_spaces() {
        let text = "   hello   world   ";
        let mut tokenizer = Tokenizer::new(text);

        assert_eq!(tokenizer.next_token(), Some("hello"));
        assert_eq!(tokenizer.next_token(), Some("world"));
        assert_eq!(tokenizer.next_token(), None);
    }
}
