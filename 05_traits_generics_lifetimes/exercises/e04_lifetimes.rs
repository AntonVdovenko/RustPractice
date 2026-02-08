/// Exercise 04: Lifetimes
///
/// In this exercise, you'll work with lifetime annotations and understand
/// how the borrow checker ensures reference validity.
///
/// Tasks:
/// 1. Fix functions that need explicit lifetime annotations
/// 2. Create structs that hold references (requiring lifetime parameters)
/// 3. Understand lifetime elision rules
/// 4. Work with 'static lifetimes
/// 5. Debug common lifetime issues
///
/// Run with: rustc e04_lifetimes.rs && ./e04_lifetimes

// TODO: Create a function longest<'a>() that returns the longer of two strings
//   - Takes two &str references
//   - Returns &str
//   - Requires explicit lifetime annotation because compiler can't infer which input
//   - Note: Both inputs must live for 'a, and the output also lives for 'a

// TODO: Create a function shortest() that returns the shorter string
//   - Similar to longest but returns the shorter one

// TODO: Create a TextRef struct that holds a reference
//   struct TextRef<'a> {
//       text: &'a str,
//   }
//   - The struct cannot outlive the reference it holds

// TODO: Implement methods on TextRef<'a>
//   - fn new(text: &'a str) -> Self
//   - fn as_str(&self) -> &str (uses elision)
//   - fn word_count(&self) -> usize
//   - fn longest_word(&self) -> &str

// TODO: Create a CachedResult<'a> struct
//   - Holds: value: T and query: &'a str
//   - Represents a cached result of a query
//   - The cache is only valid as long as the query string is valid

// TODO: Create a function cache_result() that:
//   - Takes a query string and some value
//   - Returns a CachedResult with proper lifetimes

// CHALLENGE: Create a function that finds the first space in a string
//   fn first_word<'a>(s: &'a str) -> &'a str
//   - Return a reference to the first word (everything before the first space)
//   - Returns the whole string if there's no space

// BONUS: Create a Tokenizer struct that:
//   - Holds a reference to the source text
//   - Can iterate through tokens
//   - All returned tokens have the lifetime of the source

fn main() {
    println!("=== Lifetime Basics ===");

    let s1 = String::from("hello");
    let s2 = "world";

    let result = longest(s1.as_str(), s2);
    println!("Longest: {}", result);

    println!("\n=== Struct with Lifetime ===");
    let text = String::from("The quick brown fox jumps over the lazy dog");
    let text_ref = TextRef::new(&text);
    println!("Text: {}", text_ref.as_str());
    println!("Word count: {}", text_ref.word_count());
    println!("Longest word: {}", text_ref.longest_word());

    println!("\n=== First Word Function ===");
    let sentence = "Hello world";
    let word = first_word(sentence);
    println!("First word: {}", word);

    println!("\n=== CachedResult ===");
    let query = String::from("rust");
    let cached = CachedResult {
        value: 42,
        query: &query,
    };
    println!("Query: {}, Result: {}", cached.query, cached.value);

    println!("\n=== Static References ===");
    let static_str: &'static str = "I live forever";
    println!("Static: {}", static_str);

    // String literals have 'static lifetime
    let name: &'static str = "Rustacean";
    println!("Name: {}", name);
}

// IMPORTANT: Add lifetime annotations where needed!
// The compiler will tell you if you're missing them.

// TODO: Add 'a lifetime parameter where needed
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// TODO: This one too
fn shortest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() < y.len() {
        x
    } else {
        y
    }
}

// TODO: Add lifetime parameter to struct
struct TextRef<'a> {
    text: &'a str,
}

// TODO: Implement methods - some will use elision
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
}

// TODO: Add lifetime parameters
struct CachedResult<'a, T> {
    value: T,
    query: &'a str,
}

// TODO: Implement or use the struct with proper lifetimes

fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

// BONUS: Tokenizer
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
        let token = rest.split_whitespace().next()?;
        self.position += rest.find(token)? + token.len();
        Some(token)
    }
}

// Run tests with: rustc --test e04_lifetimes.rs && ./e04_lifetimes
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("a", "bb"), "bb");
    }

    #[test]
    fn test_shortest() {
        assert_eq!(shortest("hello", "hi"), "hi");
        assert_eq!(shortest("a", "bb"), "a");
    }

    #[test]
    fn test_text_ref() {
        let text = "hello world rust programming";
        let text_ref = TextRef::new(text);
        assert_eq!(text_ref.word_count(), 4);
        assert_eq!(text_ref.longest_word(), "programming");
    }

    #[test]
    fn test_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("hello"), "hello");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn test_cached_result() {
        let query = String::from("test");
        let cached: CachedResult<i32> = CachedResult {
            value: 100,
            query: &query,
        };
        assert_eq!(cached.value, 100);
        assert_eq!(cached.query, "test");
    }

    #[test]
    fn test_static_lifetime() {
        let s: &'static str = "forever";
        assert_eq!(s, "forever");
    }

    #[test]
    fn test_tokenizer() {
        let text = "hello world rust";
        let mut tokenizer = Tokenizer::new(text);

        assert_eq!(tokenizer.next_token(), Some("hello"));
        assert_eq!(tokenizer.next_token(), Some("world"));
        // Note: The tokenizer logic is simplified for this exercise
    }
}
