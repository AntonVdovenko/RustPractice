use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

// TODO: Define a TodoItem struct
// Fields: id (usize), title (String), completed (bool)
struct TodoItem {
    // TODO: Add fields
}

impl TodoItem {
    // TODO: Implement a new() constructor
    // Signature: fn new(id: usize, title: String) -> Self
    fn new(id: usize, title: String) -> Self {
        todo!()
    }

    // TODO: Implement a display_str() method that returns formatted string
    // Format: "1. [ ] Buy milk" for incomplete or "1. [x] Buy milk" for complete
    fn display_str(&self) -> String {
        todo!()
    }
}

// TODO: Define a Todos struct to hold the collection
// Fields: items (Vec<TodoItem>), next_id (usize)
struct Todos {
    // TODO: Add fields
}

impl Todos {
    // TODO: Implement new() constructor that creates an empty Todos
    fn new() -> Self {
        todo!()
    }

    // TODO: Implement load() that reads todos from "todos.txt"
    // Format: Each line is "id|title|completed"
    // Example: "1|Buy milk|true"
    // Should parse each line and populate items vec
    // If file doesn't exist, return empty Todos
    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        todo!()
    }

    // TODO: Implement save() that writes todos to "todos.txt"
    // Format: Each line is "id|title|completed"
    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        todo!()
    }

    // TODO: Implement add() method
    // Creates new TodoItem and appends to items
    // Increments next_id for future items
    // Saves to file
    fn add(&mut self, title: String) -> Result<usize, Box<dyn std::error::Error>> {
        todo!()
    }

    // TODO: Implement list() method
    // Returns a reference to items vec
    fn list(&self) -> &Vec<TodoItem> {
        todo!()
    }

    // TODO: Implement list_done() method
    // Returns Vec of completed todos (filter items)
    fn list_done(&self) -> Vec<&TodoItem> {
        todo!()
    }

    // TODO: Implement list_todo() method
    // Returns Vec of incomplete todos (filter items)
    fn list_todo(&self) -> Vec<&TodoItem> {
        todo!()
    }

    // TODO: Implement complete() method
    // Takes an id, finds the todo, marks it as completed
    // Saves to file, returns Err if id not found
    fn complete(&mut self, id: usize) -> Result<(), Box<dyn std::error::Error>> {
        todo!()
    }

    // TODO: Implement remove() method
    // Takes an id, removes the todo from items
    // Saves to file, returns Err if id not found
    fn remove(&mut self, id: usize) -> Result<(), Box<dyn std::error::Error>> {
        todo!()
    }
}

fn print_help() {
    println!("Todo App - Commands:");
    println!("  add <title>      - Add a new todo");
    println!("  list             - Show all todos");
    println!("  list done        - Show completed todos");
    println!("  list todo        - Show pending todos");
    println!("  complete <id>    - Mark a todo as done");
    println!("  remove <id>      - Delete a todo");
    println!("  help             - Show this help");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // TODO: Load todos from file
    let mut todos = match Todos::load() {
        Ok(t) => t,
        Err(_) => Todos::new(),
    };

    if args.len() < 2 {
        println!("No command provided. Type 'help' for available commands.");
        return;
    }

    let command = &args[1];

    // TODO: Use match on command to dispatch to appropriate handler
    match command.as_str() {
        // TODO: "add" - requires args[2], creates new todo
        // TODO: "list" - show all todos if no filter, or filter by done/todo
        // TODO: "complete" - requires args[2] as id
        // TODO: "remove" - requires args[2] as id
        // TODO: "help" - call print_help()
        // TODO: _ (default) - print "Unknown command"
        "help" => print_help(),
        _ => println!("Unknown command: {}. Type 'help' for available commands.", command),
    }
}
