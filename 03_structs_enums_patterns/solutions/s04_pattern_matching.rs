// Solution 04: Pattern Matching
//
// Demonstrates exhaustive pattern matching with destructuring,
// guards, nested patterns, and shorthand syntax (if let, while let).

enum Event {
    Click { x: i32, y: i32 },
    KeyPress(char),
    Quit,
    WindowResize(u32, u32),
}

fn handle_event(event: Event) -> String {
    match event {
        Event::Click { x, y } => format!("Clicked at ({}, {})", x, y),
        Event::KeyPress(c) => format!("Key pressed: {}", c),
        Event::Quit => String::from("Quit event"),
        Event::WindowResize(w, h) => format!("Window resized to {}x{}", w, h),
    }
}

fn handle_click(event: Event) -> Option<(i32, i32)> {
    if let Event::Click { x, y } = event {
        Some((x, y))
    } else {
        None
    }
}

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn describe_location(point: Point) -> String {
    match point {
        Point { x: 0, y: 0 } => String::from("Origin"),
        Point { x: 0, y } => format!("On Y-axis at {}", y),
        Point { x, y: 0 } => format!("On X-axis at {}", x),
        Point { x, y } if x > 0 && y > 0 => {
            format!("First quadrant: ({}, {})", x, y)
        }
        Point { x, y } if x < 0 && y > 0 => {
            format!("Second quadrant: ({}, {})", x, y)
        }
        Point { x, y } if x < 0 && y < 0 => {
            format!("Third quadrant: ({}, {})", x, y)
        }
        Point { x, y } if x > 0 && y < 0 => {
            format!("Fourth quadrant: ({}, {})", x, y)
        }
        Point { x, y } => format!("Point ({}, {})", x, y),
    }
}

enum TrainingStatus {
    NotStarted,
    InProgress {
        epoch: u32,
        loss: f32,
        total_epochs: u32,
    },
    Completed {
        accuracy: f32,
        model_path: String,
        duration_secs: u32,
    },
    Failed {
        error: String,
    },
}

impl TrainingStatus {
    fn display(&self) -> String {
        match self {
            TrainingStatus::NotStarted => String::from("Training not started"),
            TrainingStatus::InProgress {
                epoch,
                loss,
                total_epochs,
            } => {
                format!("Epoch {}/{} - Loss: {:.4}", epoch, total_epochs, loss)
            }
            TrainingStatus::Completed {
                accuracy,
                model_path,
                duration_secs,
            } => {
                format!(
                    "Training complete! Accuracy: {:.1}%, saved to {} (took {} seconds)",
                    accuracy * 100.0,
                    model_path,
                    duration_secs
                )
            }
            TrainingStatus::Failed { error } => {
                format!("Training failed: {}", error)
            }
        }
    }

    fn is_complete(&self) -> bool {
        matches!(self, TrainingStatus::Completed { .. })
    }

    fn current_progress(&self) -> Option<f32> {
        match self {
            TrainingStatus::InProgress {
                epoch,
                total_epochs,
                ..
            } => Some((epoch as f32 / total_epochs as f32) * 100.0),
            _ => None,
        }
    }
}

enum Message {
    Text(String),
    Image(String, u32),
    Error { code: i32, msg: String },
    TypingIndicator { user_id: u32 },
}

fn process_message(msg: Message) -> String {
    match msg {
        Message::Text(text) => format!("Text message: {}", text),
        Message::Image(path, size) => format!("Image: {} ({} bytes)", path, size),
        Message::Error { code: 500, msg } => format!("Server error: {}", msg),
        Message::Error { code, msg } => format!("Error {}: {}", code, msg),
        Message::TypingIndicator { user_id } => format!("User {} is typing...", user_id),
    }
}

fn process_events(mut events: Vec<Event>) -> Vec<String> {
    let mut results = Vec::new();

    while let Some(event) = events.pop() {
        results.push(handle_event(event));
    }

    results
}

trait LocationDescriber {
    fn describe_location(&self) -> String;
}

impl LocationDescriber for Point {
    fn describe_location(&self) -> String {
        describe_location(Point {
            x: self.x,
            y: self.y,
        })
    }
}

fn main() {
    println!("=== Pattern Matching Tests ===\n");

    println!("--- Event Handling ---");
    let events = vec![
        Event::Click { x: 10, y: 20 },
        Event::KeyPress('a'),
        Event::Quit,
        Event::WindowResize(800, 600),
    ];

    for event in events {
        println!("{}", handle_event(event));
    }

    println!("\n--- Click Handler ---");
    let click_event = Event::Click { x: 100, y: 150 };
    if let Some((x, y)) = handle_click(click_event) {
        println!("Clicked at ({}, {})", x, y);
    }

    let key_event = Event::KeyPress('x');
    if let Some(_) = handle_click(key_event) {
        println!("This shouldn't print");
    } else {
        println!("Not a click event");
    }

    println!("\n--- Location Tests ---");
    let points = vec![
        Point { x: 0, y: 0 },
        Point { x: 5, y: 0 },
        Point { x: 0, y: 5 },
        Point { x: 3, y: 4 },
        Point { x: -2, y: 3 },
        Point { x: -5, y: -2 },
        Point { x: 4, y: -3 },
    ];

    for point in points {
        println!("{}", point.describe_location());
    }

    println!("\n--- ML Training Status ---");
    let statuses = vec![
        TrainingStatus::NotStarted,
        TrainingStatus::InProgress {
            epoch: 5,
            loss: 0.42,
            total_epochs: 100,
        },
        TrainingStatus::InProgress {
            epoch: 100,
            loss: 0.05,
            total_epochs: 100,
        },
        TrainingStatus::Completed {
            accuracy: 0.952,
            model_path: String::from("./models/best.bin"),
            duration_secs: 3600,
        },
        TrainingStatus::Failed {
            error: String::from("Out of memory"),
        },
    ];

    for status in &statuses {
        println!("{}", status.display());
        println!("  Complete? {}", status.is_complete());
        if let Some(progress) = status.current_progress() {
            println!("  Progress: {:.1}%", progress);
        }
    }

    println!("\n--- Message Processing ---");
    let messages = vec![
        Message::Text(String::from("Hello!")),
        Message::Image(String::from("photo.jpg"), 2048),
        Message::Error {
            code: 404,
            msg: String::from("Not found"),
        },
        Message::Error {
            code: 500,
            msg: String::from("Server error"),
        },
        Message::TypingIndicator { user_id: 42 },
    ];

    for msg in messages {
        println!("{:?} -> {}", msg, process_message(msg));
    }

    println!("\n--- Process Events Stack ---");
    let event_list = vec![
        Event::Click { x: 10, y: 20 },
        Event::KeyPress('z'),
        Event::WindowResize(1024, 768),
    ];
    let results = process_events(event_list);
    for result in results {
        println!("{}", result);
    }
}
