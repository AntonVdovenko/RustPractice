use std::fmt;
use std::fs;

#[derive(Debug, Clone, PartialEq)]
enum Node {
    Heading { level: u8, text: String },
    Paragraph(String),
    BulletList(Vec<String>),
    CodeBlock(String),
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Node::Heading { level, text } => {
                write!(f, "<h{}>{}</h{}>", level, text, level)
            }
            Node::Paragraph(text) => {
                write!(f, "<p>{}</p>", text)
            }
            Node::BulletList(items) => {
                write!(f, "<ul>\n")?;
                for item in items {
                    write!(f, "<li>{}</li>\n", item)?;
                }
                write!(f, "</ul>")
            }
            Node::CodeBlock(code) => {
                write!(f, "<pre><code>{}</code></pre>", escape_html(code))
            }
        }
    }
}

fn escape_html(text: &str) -> String {
    text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("'", "&#39;")
}

fn parse_inline(text: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            // Find closing **
            let start = i + 2;
            let mut j = start;
            while j + 1 < chars.len() {
                if chars[j] == '*' && chars[j + 1] == '*' {
                    let bold_text: String = chars[start..j].iter().collect();
                    result.push_str("<strong>");
                    result.push_str(&bold_text);
                    result.push_str("</strong>");
                    i = j + 2;
                    break;
                }
                j += 1;
            }
            if j + 1 >= chars.len() {
                // No closing ** found
                result.push(chars[i]);
                i += 1;
            }
        } else if chars[i] == '*' {
            // Find closing *
            let start = i + 1;
            let mut j = start;
            while j < chars.len() {
                if chars[j] == '*' {
                    let italic_text: String = chars[start..j].iter().collect();
                    result.push_str("<em>");
                    result.push_str(&italic_text);
                    result.push_str("</em>");
                    i = j + 1;
                    break;
                }
                j += 1;
            }
            if j >= chars.len() {
                // No closing * found
                result.push(chars[i]);
                i += 1;
            }
        } else if chars[i] == '`' {
            // Find closing `
            let start = i + 1;
            let mut j = start;
            while j < chars.len() {
                if chars[j] == '`' {
                    let code_text: String = chars[start..j].iter().collect();
                    result.push_str("<code>");
                    result.push_str(&code_text);
                    result.push_str("</code>");
                    i = j + 1;
                    break;
                }
                j += 1;
            }
            if j >= chars.len() {
                // No closing ` found
                result.push(chars[i]);
                i += 1;
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }

    result
}

fn parse(markdown: &str) -> Vec<Node> {
    let mut nodes = Vec::new();
    let lines: Vec<&str> = markdown.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        // Empty line, skip
        if line.is_empty() {
            i += 1;
            continue;
        }

        // Code block
        if line.starts_with("```") {
            let mut code = String::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            if i < lines.len() {
                i += 1; // Skip closing ```
            }
            nodes.push(Node::CodeBlock(code.trim_end().to_string()));
            continue;
        }

        // Heading
        if line.starts_with('#') {
            let level = line.chars().take_while(|c| *c == '#').count() as u8;
            let text = line[level as usize..].trim();
            let formatted = parse_inline(text);
            nodes.push(Node::Heading {
                level,
                text: formatted,
            });
            i += 1;
            continue;
        }

        // List
        if line.starts_with("- ") {
            let mut items = Vec::new();
            while i < lines.len() {
                let current = lines[i].trim();
                if current.starts_with("- ") {
                    let item_text = current[2..].trim();
                    items.push(parse_inline(item_text));
                    i += 1;
                } else if current.is_empty() {
                    i += 1;
                    break;
                } else {
                    break;
                }
            }
            nodes.push(Node::BulletList(items));
            continue;
        }

        // Paragraph
        let mut para = String::new();
        while i < lines.len() {
            let current = lines[i].trim();
            if current.is_empty() {
                i += 1;
                break;
            }
            if current.starts_with('#') || current.starts_with("- ") || current.starts_with("```") {
                break;
            }
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(current);
            i += 1;
        }
        if !para.is_empty() {
            let formatted = parse_inline(&para);
            nodes.push(Node::Paragraph(formatted));
        }
    }

    nodes
}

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

    let markdown = match fs::read_to_string(&args[1]) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    let nodes = parse(&markdown);
    let html = render(&nodes);

    println!("{}", html);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_bold() {
        assert_eq!(parse_inline("**bold**"), "<strong>bold</strong>");
        assert_eq!(
            parse_inline("This is **bold** text"),
            "This is <strong>bold</strong> text"
        );
    }

    #[test]
    fn test_inline_italic() {
        assert_eq!(parse_inline("*italic*"), "<em>italic</em>");
        assert_eq!(
            parse_inline("This is *italic* text"),
            "This is <em>italic</em> text"
        );
    }

    #[test]
    fn test_inline_code() {
        assert_eq!(parse_inline("`code`"), "<code>code</code>");
        assert_eq!(
            parse_inline("Use `let x = 5;` in Rust"),
            "Use <code>let x = 5;</code> in Rust"
        );
    }

    #[test]
    fn test_inline_mixed() {
        let result = parse_inline("**bold** and *italic* and `code`");
        assert_eq!(
            result,
            "<strong>bold</strong> and <em>italic</em> and <code>code</code>"
        );
    }

    #[test]
    fn test_parse_heading() {
        let nodes = parse("# Hello");
        assert_eq!(nodes.len(), 1);
        match &nodes[0] {
            Node::Heading { level, text } => {
                assert_eq!(*level, 1);
                assert_eq!(text, "Hello");
            }
            _ => panic!("Expected Heading"),
        }
    }

    #[test]
    fn test_parse_heading_levels() {
        let nodes = parse("## Subheading");
        match &nodes[0] {
            Node::Heading { level, .. } => {
                assert_eq!(*level, 2);
            }
            _ => panic!("Expected Heading"),
        }

        let nodes = parse("### Subsubheading");
        match &nodes[0] {
            Node::Heading { level, .. } => {
                assert_eq!(*level, 3);
            }
            _ => panic!("Expected Heading"),
        }
    }

    #[test]
    fn test_parse_paragraph() {
        let nodes = parse("This is a paragraph");
        assert_eq!(nodes.len(), 1);
        match &nodes[0] {
            Node::Paragraph(text) => {
                assert_eq!(text, "This is a paragraph");
            }
            _ => panic!("Expected Paragraph"),
        }
    }

    #[test]
    fn test_parse_paragraph_with_formatting() {
        let nodes = parse("This is **bold** text");
        match &nodes[0] {
            Node::Paragraph(text) => {
                assert_eq!(text, "This is <strong>bold</strong> text");
            }
            _ => panic!("Expected Paragraph"),
        }
    }

    #[test]
    fn test_parse_list() {
        let nodes = parse("- Item 1\n- Item 2\n- Item 3");
        assert_eq!(nodes.len(), 1);
        match &nodes[0] {
            Node::BulletList(items) => {
                assert_eq!(items.len(), 3);
                assert_eq!(items[0], "Item 1");
                assert_eq!(items[1], "Item 2");
                assert_eq!(items[2], "Item 3");
            }
            _ => panic!("Expected BulletList"),
        }
    }

    #[test]
    fn test_parse_code_block() {
        let markdown = "```\nlet x = 5;\nprintln!(\"{}\", x);\n```";
        let nodes = parse(markdown);
        assert_eq!(nodes.len(), 1);
        match &nodes[0] {
            Node::CodeBlock(code) => {
                assert!(code.contains("let x = 5"));
                assert!(code.contains("println!"));
            }
            _ => panic!("Expected CodeBlock"),
        }
    }

    #[test]
    fn test_integration() {
        let markdown = "# Heading\n\nThis is **bold** text.\n\n- Item 1\n- Item 2";
        let nodes = parse(markdown);
        assert_eq!(nodes.len(), 3);

        match &nodes[0] {
            Node::Heading { level, .. } => assert_eq!(*level, 1),
            _ => panic!("Expected Heading"),
        }

        match &nodes[1] {
            Node::Paragraph(text) => assert!(text.contains("<strong>bold</strong>")),
            _ => panic!("Expected Paragraph"),
        }

        match &nodes[2] {
            Node::BulletList(items) => assert_eq!(items.len(), 2),
            _ => panic!("Expected BulletList"),
        }
    }

    #[test]
    fn test_display_heading() {
        let node = Node::Heading {
            level: 1,
            text: "Title".to_string(),
        };
        assert_eq!(format!("{}", node), "<h1>Title</h1>");
    }

    #[test]
    fn test_display_paragraph() {
        let node = Node::Paragraph("Hello world".to_string());
        assert_eq!(format!("{}", node), "<p>Hello world</p>");
    }

    #[test]
    fn test_display_list() {
        let node = Node::BulletList(vec!["Item 1".to_string(), "Item 2".to_string()]);
        let result = format!("{}", node);
        assert!(result.contains("<ul>"));
        assert!(result.contains("<li>Item 1</li>"));
        assert!(result.contains("<li>Item 2</li>"));
        assert!(result.contains("</ul>"));
    }
}
