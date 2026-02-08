/// Exercise 01: Traits
///
/// In this exercise, you'll define and implement traits.
///
/// Tasks:
/// 1. Define a `Summarizable` trait with a `summarize()` method
/// 2. Create `Article` and `Tweet` structs
/// 3. Implement `Summarizable` for both
/// 4. Implement `Display` for a custom type
/// 5. Create a function that accepts any type implementing Summarizable
///
/// Run with: rustc e01_traits.rs && ./e01_traits

use std::fmt;

// TODO: Define the Summarizable trait
// It should have one method: fn summarize(&self) -> String;

// TODO: Define the Article struct
// Fields: title (String), author (String), content (String)

// TODO: Define the Tweet struct
// Fields: username (String), content (String), retweets (u32)

// TODO: Implement Summarizable for Article
// summarize() should return format!("{} by {}", title, author)

// TODO: Implement Summarizable for Tweet
// summarize() should return format!("{}: {} (retweets: {})", username, content, retweets)

// TODO: Implement Display for Article
// This is similar to Summarizable, but uses the Display trait
// fmt() method should write the summary

// TODO: Create a function notify() that takes &impl Summarizable
// and prints the summary

// TODO: Create a function notify_multiple() that takes &[&dyn Summarizable]
// and prints summaries for all items (dynamic dispatch)

// BONUS: Create a function notify_dynamic() that takes Vec<Box<dyn Summarizable>>

fn main() {
    // Create test data
    let article = Article {
        title: "Rust Ownership".to_string(),
        author: "Jane".to_string(),
        content: "Understanding ownership is key...".to_string(),
    };

    let tweet = Tweet {
        username: "@rustlang".to_string(),
        content: "Traits are awesome!".to_string(),
        retweets: 1234,
    };

    println!("=== Static Dispatch (impl Trait) ===");
    notify(&article);
    notify(&tweet);

    println!("\n=== Display Trait ===");
    println!("{}", article);

    println!("\n=== Dynamic Dispatch (&dyn Trait) ===");
    let summaries: Vec<&dyn Summarizable> = vec![&article, &tweet];
    notify_multiple(&summaries);

    println!("\n=== Trait Objects (Box<dyn Trait>) ===");
    let boxed: Vec<Box<dyn Summarizable>> = vec![
        Box::new(Article {
            title: "Advanced Traits".to_string(),
            author: "Bob".to_string(),
            content: "...".to_string(),
        }),
        Box::new(Tweet {
            username: "@user".to_string(),
            content: "Learning Rust!".to_string(),
            retweets: 42,
        }),
    ];
    notify_dynamic(boxed);
}

// Run tests with: rustc --test e01_traits.rs && ./e01_traits
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_article_summarize() {
        let article = Article {
            title: "Test".to_string(),
            author: "Author".to_string(),
            content: "Content".to_string(),
        };
        assert_eq!(article.summarize(), "Test by Author");
    }

    #[test]
    fn test_tweet_summarize() {
        let tweet = Tweet {
            username: "@user".to_string(),
            content: "Hello".to_string(),
            retweets: 10,
        };
        assert!(tweet.summarize().contains("@user"));
        assert!(tweet.summarize().contains("Hello"));
    }

    #[test]
    fn test_display() {
        let article = Article {
            title: "Test".to_string(),
            author: "Author".to_string(),
            content: "Content".to_string(),
        };
        let display_str = format!("{}", article);
        assert!(display_str.contains("Test"));
    }
}
