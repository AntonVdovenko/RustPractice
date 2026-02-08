# Project 4: Simple Markdown Parser

## Overview
Build a parser that converts a subset of Markdown syntax to HTML. This is an advanced project that teaches parsing, ASTs (Abstract Syntax Trees), traits, pattern matching, and string manipulation.

## What You'll Learn
- **Enums** — Defining AST nodes to represent document structure
- **Traits** — Implementing Display or custom traits for rendering
- **Pattern Matching** — Sophisticated matching patterns for parsing
- **String Iterators** — Walking through character-by-character or line-by-line
- **Recursion** — Parsing nested structures (e.g., emphasis in paragraphs)
- **Tests** — Writing comprehensive unit tests
- **Ownership** — Managing lifetimes when parsing and transforming
- **Advanced String Methods** — Using trim, strip_prefix, chars, etc.

## Supported Markdown
Your parser should handle:
- **Headings**: `# H1`, `## H2`, `### H3`
- **Bold**: `**bold text**`
- **Italic**: `*italic text*`
- **Code (inline)**: `` `code` ``
- **Unordered lists**: `- item`, `- item`
- **Paragraphs**: Blank lines separate paragraphs
- **Code blocks**: Triple backticks ` ``` `

## Project Requirements
1. Create an enum for AST nodes: `enum Node { Heading { level, text }, Paragraph(String), ... }`
2. Implement a parser that converts Markdown to Vec<Node>
3. Implement HTML rendering (either via impl Display or a render function)
4. Handle inline formatting (bold, italic, code) within paragraphs and headings
5. Parse block-level elements (headings, paragraphs, lists, code blocks)
6. Write comprehensive tests using `#[test]` and `#[cfg(test)]`

## Architecture
```
Input: "# Hello\n\nThis is **bold** text."
       |
       v
    [Parse]
       |
       v
AST: [Heading(1, "Hello"), Paragraph("This is <b>bold</b> text.")]
       |
       v
   [Render]
       |
       v
Output: "<h1>Hello</h1>\n<p>This is <b>bold</b> text.</p>"
```

## Hints
- Use `enum Node` for different element types
- Implement a `parse_inline()` function to handle bold, italic, code within text
- Use character-by-character iteration to find markers (`*`, `**`, ` ` `)
- Start with block parsing (line by line), then add inline parsing
- Write tests as you go!
- For simplicity, assume well-formed input initially
- Use pattern matching to handle different node types during rendering

## Example Usage
```bash
$ cat > example.md << 'EOF'
# Welcome

This is a paragraph with **bold** and *italic* text.

## Subsection

- Item 1
- Item 2
- Item 3

Code example: `let x = 5;`
EOF

$ ./markdown example.md
<h1>Welcome</h1>
<p>This is a paragraph with <strong>bold</strong> and <em>italic</em> text.</p>
<h2>Subsection</h2>
<ul>
<li>Item 1</li>
<li>Item 2</li>
<li>Item 3</li>
</ul>
<p>Code example: <code>let x = 5;</code></p>
```

## Testing Your Solution
```bash
rustc --test solution.rs -o tests && ./tests
rustc starter.rs -o markdown
./markdown test.md
```

## Challenges
- Support nested lists (indentation)
- Add table support
- Implement strikethrough: `~~text~~`
- Add definition lists
- Support links: `[text](url)` and images: `![alt](url)`
- Implement smart typography (smart quotes, dashes, etc.)

## Next Steps
- Build a full Markdown to HTML converter
- Add a web interface that previews Markdown in real-time
- Optimize the parser for very large documents
- Add support for GitHub Flavored Markdown (GFM) extensions
