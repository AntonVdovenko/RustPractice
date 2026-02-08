/// Solution 01: Traits
///
/// Complete solution demonstrating trait definition, implementation,
/// and usage with both static and dynamic dispatch.

use std::fmt;

// Define the Summarizable trait
trait Summarizable {
    fn summarize(&self) -> String;
}

// Define Article struct
struct Article {
    title: String,
    author: String,
    content: String,
}

// Define Tweet struct
struct Tweet {
    username: String,
    content: String,
    retweets: u32,
}

// Implement Summarizable for Article
impl Summarizable for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

// Implement Summarizable for Tweet
impl Summarizable for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {} (retweets: {})", self.username, self.content, self.retweets)
    }
}

// Implement Display for Article
impl fmt::Display for Article {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.summarize())
    }
}

// Implement Display for Tweet
impl fmt::Display for Tweet {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.summarize())
    }
}

// Static dispatch: accepts any type implementing Summarizable
fn notify<T: Summarizable>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// Dynamic dispatch: accepts trait objects
fn notify_multiple(items: &[&dyn Summarizable]) {
    for item in items {
        println!("Breaking news! {}", item.summarize());
    }
}

// Trait objects in vectors
fn notify_dynamic(items: Vec<Box<dyn Summarizable>>) {
    for item in items {
        println!("Breaking news! {}", item.summarize());
    }
}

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
    println!("{}", tweet);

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
        let summary = tweet.summarize();
        assert!(summary.contains("@user"));
        assert!(summary.contains("Hello"));
        assert!(summary.contains("10"));
    }

    #[test]
    fn test_display() {
        let article = Article {
            title: "Test".to_string(),
            author: "Author".to_string(),
            content: "Content".to_string(),
        };
        let display_str = format!("{}", article);
        assert_eq!(display_str, "Test by Author");
    }

    #[test]
    fn test_trait_object_mixed() {
        let summaries: Vec<&dyn Summarizable> = vec![
            &Article {
                title: "A".to_string(),
                author: "B".to_string(),
                content: "C".to_string(),
            },
            &Tweet {
                username: "U".to_string(),
                content: "C".to_string(),
                retweets: 0,
            },
        ];
        assert_eq!(summaries.len(), 2);
    }
}
