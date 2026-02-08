# Project 3: Todo CLI App

## Overview
Build a command-line todo list application that stores tasks persistently in a file. This project teaches working with structs, enums, collections, file I/O, serialization, and more complex control flow.

## What You'll Learn
- **Structs** — Defining custom data types with multiple fields
- **Enums** — Representing different variants (e.g., task status)
- **Vec Collections** — Dynamic arrays and their methods
- **Pattern Matching** — Using match for command dispatch and error handling
- **Trait Objects** — Using Box<dyn Error> for flexible error handling
- **String Parsing** — Parsing custom file formats (manual serialization)
- **Iterators** — Using methods like .filter(), .find(), .enumerate()
- **Ownership & Borrowing** — Passing data between functions
- **File I/O** — Reading and writing files

## Project Requirements
1. Store todos with: id, title, completed status
2. Support commands:
   - `add <title>` — Add a new todo
   - `list` — Show all todos
   - `list done` — Show only completed todos
   - `list todo` — Show only pending todos
   - `complete <id>` — Mark a todo as done
   - `remove <id>` — Delete a todo
   - `help` — Show available commands
3. Persist todos to a file (todos.txt)
4. Auto-load todos on startup
5. Handle invalid IDs and malformed commands gracefully
6. Use a simple text format for storage (not JSON or CSV)

## Hints
- Define `struct TodoItem { id: usize, title: String, completed: bool }`
- Define `enum Status { Pending, Done }` or use bool for simpler approach
- Implement methods with `impl TodoItem` for display
- Use `Display` trait for nice printing
- Implement save/load functions that parse a custom format
- Use BufReader for efficient file reading
- Format: `id|title|completed` (pipe-separated) for each line

## Example Usage
```
$ ./todo add Buy milk
Added todo #1: Buy milk

$ ./todo add Learn Rust
Added todo #2: Learn Rust

$ ./todo list
1. [ ] Buy milk
2. [ ] Learn Rust

$ ./todo complete 1
Marked todo #1 as done

$ ./todo list
1. [x] Buy milk
2. [ ] Learn Rust

$ ./todo list done
1. [x] Buy milk

$ ./todo remove 2
Removed todo #2

$ ./todo list
1. [x] Buy milk
```

## File Format Example
```
1|Buy milk|true
2|Learn Rust|false
3|Make coffee|true
```

## Testing Your Solution
```bash
# Clean up any old todos.txt
rm -f todos.txt

rustc starter.rs -o todo
./todo add Buy groceries
./todo add Learn Rust
./todo list
./todo complete 1
./todo list
./todo list done
./todo remove 2
./todo list
```

Verify todos.txt was created and updated correctly:
```bash
cat todos.txt
```

## Challenges
- Add due dates to todos with format: `add <title> --due YYYY-MM-DD`
- Implement search: `search <keyword>`
- Add priorities: `add <title> --priority high|medium|low`
- Implement undo/redo
- Add categories/tags to todos

## Next Steps
- Add a simple web interface (using std::net if you want to explore networking)
- Migrate to JSON format (parse manually, no serde crate)
- Add filtering by multiple criteria
- Implement a text-based UI with multiple screens
