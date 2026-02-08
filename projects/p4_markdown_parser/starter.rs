use std::fmt;
use std::fs;

// TODO: Define an enum for AST nodes
// Variants should include:
// - Heading { level: u8, text: String } — for # ## ###
// - Paragraph(String) — for regular text
// - BulletList(Vec<String>) — for unordered lists
// - CodeBlock(String) — for triple-backtick blocks
// - InlineCode(String) — for `code` (probably part of Paragraph rendering)
#[derive(Debug, Clone, PartialEq)]
enum Node {
    // TODO: Add variants
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: Implement Display to render Node as HTML
        // Examples:
        // Heading(1, "Hello") -> <h1>Hello</h1>
        // Paragraph("text") -> <p>text</p>
        // CodeBlock("code") -> <pre><code>code</code></pre>
        // etc.
        todo!()
    }
}

// TODO: Implement a parse_inline() function
// Function signature: fn parse_inline(text: &str) -> String
// Requirements:
// - Convert **bold** to <strong>bold</strong>
// - Convert *italic* to <em>italic</em>
// - Convert `code` to <code>code</code>
// - Handle nested formatting carefully
// - Preserve unformatted text
// Hint: Iterate through chars, looking for markers (*, `, etc.)
fn parse_inline(text: &str) -> String {
    todo!()
}

// TODO: Implement a parse() function
// Function signature: fn parse(markdown: &str) -> Vec<Node>
// Requirements:
// - Split input by double newlines to separate blocks
// - Detect block type: heading, list, code block, or paragraph
// - For headings, count leading # and extract text
// - For lists, collect consecutive lines starting with -
// - For code blocks, extract content between ``` markers
// - For paragraphs, apply parse_inline() to get formatted text
// - Return Vec of Nodes
fn parse(markdown: &str) -> Vec<Node> {
    todo!()
}

// TODO: Implement render() function or use Display
// Function signature: fn render(nodes: &[Node]) -> String
// Or just use the Display impl and join results
fn render(nodes: &[Node]) -> String {
    nodes
        .iter()
        .map(|node| format!("{}", node))
        .collect::<Vec<_>>()
        .join("\n")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        println!("Usage: markdown <file>");
        return;
    }

    // TODO: Read file
    let markdown = match fs::read_to_string(&args[1]) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    // TODO: Parse and render
    let nodes = parse(&markdown);
    let html = render(&nodes);

    println!("{}", html);
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: Test parse_inline() for bold formatting
    // Should convert "**bold**" to "<strong>bold</strong>"
    #[test]
    fn test_inline_bold() {
        todo!()
    }

    // TODO: Test parse_inline() for italic formatting
    // Should convert "*italic*" to "<em>italic</em>"
    #[test]
    fn test_inline_italic() {
        todo!()
    }

    // TODO: Test parse_inline() for code formatting
    // Should convert "`code`" to "<code>code</code>"
    #[test]
    fn test_inline_code() {
        todo!()
    }

    // TODO: Test parse() for headings
    #[test]
    fn test_parse_heading() {
        todo!()
    }

    // TODO: Test parse() for paragraphs
    #[test]
    fn test_parse_paragraph() {
        todo!()
    }

    // TODO: Test parse() for lists
    #[test]
    fn test_parse_list() {
        todo!()
    }

    // TODO: Test parse() for code blocks
    #[test]
    fn test_parse_code_block() {
        todo!()
    }

    // TODO: Test integration with complex markdown
    #[test]
    fn test_integration() {
        todo!()
    }
}
