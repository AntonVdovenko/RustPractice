use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

#[derive(Clone)]
struct TodoItem {
    id: usize,
    title: String,
    completed: bool,
}

impl TodoItem {
    fn new(id: usize, title: String) -> Self {
        TodoItem {
            id,
            title,
            completed: false,
        }
    }

    fn display_str(&self) -> String {
        let status = if self.completed { "x" } else { " " };
        format!("{}. [{}] {}", self.id, status, self.title)
    }

    fn to_file_format(&self) -> String {
        format!("{}|{}|{}", self.id, self.title, self.completed)
    }
}

struct Todos {
    items: Vec<TodoItem>,
    next_id: usize,
}

impl Todos {
    fn new() -> Self {
        Todos {
            items: Vec::new(),
            next_id: 1,
        }
    }

    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = "todos.txt";

        if !std::path::Path::new(path).exists() {
            return Ok(Todos::new());
        }

        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let mut todos = Todos::new();
        let mut max_id = 0;

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split('|').collect();

            if parts.len() == 3 {
                if let Ok(id) = parts[0].parse::<usize>() {
                    let title = parts[1].to_string();
                    if let Ok(completed) = parts[2].parse::<bool>() {
                        let item = TodoItem {
                            id,
                            title,
                            completed,
                        };

                        if id > max_id {
                            max_id = id;
                        }

                        todos.items.push(item);
                    }
                }
            }
        }

        todos.next_id = max_id + 1;
        Ok(todos)
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = File::create("todos.txt")?;

        for item in &self.items {
            writeln!(file, "{}", item.to_file_format())?;
        }

        Ok(())
    }

    fn add(&mut self, title: String) -> Result<usize, Box<dyn std::error::Error>> {
        let item = TodoItem::new(self.next_id, title);
        let id = self.next_id;
        self.items.push(item);
        self.next_id += 1;
        self.save()?;
        Ok(id)
    }

    fn list(&self) -> &Vec<TodoItem> {
        &self.items
    }

    fn list_done(&self) -> Vec<&TodoItem> {
        self.items.iter().filter(|item| item.completed).collect()
    }

    fn list_todo(&self) -> Vec<&TodoItem> {
        self.items.iter().filter(|item| !item.completed).collect()
    }

    fn complete(&mut self, id: usize) -> Result<(), Box<dyn std::error::Error>> {
        for item in &mut self.items {
            if item.id == id {
                item.completed = true;
                self.save()?;
                return Ok(());
            }
        }
        Err("Todo not found".into())
    }

    fn remove(&mut self, id: usize) -> Result<(), Box<dyn std::error::Error>> {
        let initial_len = self.items.len();
        self.items.retain(|item| item.id != id);

        if self.items.len() < initial_len {
            self.save()?;
            Ok(())
        } else {
            Err("Todo not found".into())
        }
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

    let mut todos = match Todos::load() {
        Ok(t) => t,
        Err(_) => Todos::new(),
    };

    if args.len() < 2 {
        println!("No command provided. Type 'help' for available commands.");
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "add" => {
            if args.len() < 3 {
                println!("Usage: todo add <title>");
                return;
            }
            let title = args[2..].join(" ");
            match todos.add(title.clone()) {
                Ok(id) => println!("Added todo #{}: {}", id, title),
                Err(e) => println!("Error: {}", e),
            }
        }
        "list" => {
            if args.len() >= 3 {
                match args[2].as_str() {
                    "done" => {
                        let done = todos.list_done();
                        if done.is_empty() {
                            println!("No completed todos");
                        } else {
                            for item in done {
                                println!("{}", item.display_str());
                            }
                        }
                    }
                    "todo" => {
                        let pending = todos.list_todo();
                        if pending.is_empty() {
                            println!("No pending todos");
                        } else {
                            for item in pending {
                                println!("{}", item.display_str());
                            }
                        }
                    }
                    _ => println!("Unknown filter: {}. Use 'done' or 'todo'", args[2]),
                }
            } else {
                let all = todos.list();
                if all.is_empty() {
                    println!("No todos yet");
                } else {
                    for item in all {
                        println!("{}", item.display_str());
                    }
                }
            }
        }
        "complete" => {
            if args.len() < 3 {
                println!("Usage: todo complete <id>");
                return;
            }
            match args[2].parse::<usize>() {
                Ok(id) => match todos.complete(id) {
                    Ok(_) => println!("Marked todo #{} as done", id),
                    Err(e) => println!("Error: {}", e),
                },
                Err(_) => println!("Invalid ID: {}", args[2]),
            }
        }
        "remove" => {
            if args.len() < 3 {
                println!("Usage: todo remove <id>");
                return;
            }
            match args[2].parse::<usize>() {
                Ok(id) => match todos.remove(id) {
                    Ok(_) => println!("Removed todo #{}", id),
                    Err(e) => println!("Error: {}", e),
                },
                Err(_) => println!("Invalid ID: {}", args[2]),
            }
        }
        "help" => print_help(),
        _ => println!("Unknown command: {}. Type 'help' for available commands.", command),
    }
}
