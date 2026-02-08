// Exercise 04: Pattern Matching
//
// In this exercise, you'll practice:
// - match expressions with complex patterns
// - Destructuring structs and enums
// - Match guards (if conditions in patterns)
// - Nested pattern matching
// - if let and while let shorthands
//
// Key insight: Pattern matching is the heart of Rust.
// It's exhaustive (compiler ensures all cases), safe, and powerful.

// TODO 1: Define an Event enum with different kinds of data
// Variants:
// - Click { x: i32, y: i32 } - struct-like
// - KeyPress(char) - tuple-like
// - Quit - unit
// - WindowResize(u32, u32) - tuple-like

enum Event {
    // TODO: Add variants here
}

// TODO 2: Implement a function that handles events with full pattern matching
fn handle_event(event: Event) -> String {
    match event {
        // TODO: Match each variant and return a descriptive string
        // Use destructuring to extract values
        _ => String::from("Unknown event"),
    }
}

// TODO 3: Implement a function that handles clicks only
// Use if let for simplicity (only care about Click events)
fn handle_click(event: Event) -> Option<(i32, i32)> {
    // TODO: Use if let to match only Click events
    // Return Some((x, y)) if Click, None otherwise
    todo!()
}

// TODO 4: Define a Point struct
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

// TODO 5: Match on Point with guards to categorize locations
fn describe_location(point: Point) -> String {
    match point {
        // TODO: Use match guards (if conditions) to describe the point
        // Examples:
        // - If x == 0 && y == 0: "Origin"
        // - If x == 0: "On Y-axis"
        // - If y == 0: "On X-axis"
        // - If x > 0 && y > 0: "First quadrant"
        // - If x < 0 && y > 0: "Second quadrant"
        // ... and so on for third and fourth quadrants
        Point { x, y } => format!("Point ({}, {})", x, y),
    }
}

// TODO 6: Define a Complex enum for an ML pipeline status
// (This is the REAL use case for Rust enums in your ML work!)
// Variants:
// - NotStarted
// - InProgress { epoch: u32, loss: f32, total_epochs: u32 }
// - Completed { accuracy: f32, model_path: String, duration_secs: u32 }
// - Failed { error: String }

enum TrainingStatus {
    // TODO: Add variants here
}

// TODO 7: Implement a method to display the status nicely
impl TrainingStatus {
    fn display(&self) -> String {
        match self {
            // TODO: Match each variant and return a formatted string
            // Examples:
            // NotStarted -> "Training not started"
            // InProgress { epoch, loss, total_epochs } -> "Epoch 5/100 - Loss: 0.45"
            // Completed { accuracy, model_path, duration_secs } -> "Training complete! Accuracy: 95.2%, saved to ./models/best.bin (took 120 seconds)"
            // Failed { error } -> "Training failed: Out of memory"
            _ => String::from("Unknown status"),
        }
    }

    fn is_complete(&self) -> bool {
        // TODO: Return true only if status is Completed
        // Use matches! macro or if let
        todo!()
    }

    fn current_progress(&self) -> Option<f32> {
        // TODO: Return the progress percentage (0-100) if InProgress
        // Return None for other states
        // Progress = (epoch / total_epochs) * 100
        todo!()
    }
}

// TODO 8: Implement nested pattern matching for a more complex type
#[derive(Debug)]
enum Message {
    Text(String),
    Image(String, u32),       // path, size_bytes
    Error { code: i32, msg: String },
    TypingIndicator { user_id: u32 },
}

fn process_message(msg: Message) -> String {
    match msg {
        // TODO: Match all variants with destructuring
        // Use guards to add conditions
        // Example: Error { code, msg: error_msg } if code == 500
        _ => String::from("Unknown message"),
    }
}

// TODO 9: Practice while let
fn process_events(mut events: Vec<Event>) -> Vec<String> {
    let mut results = Vec::new();

    // TODO: Use while let to pop events and process them
    // while let Some(event) = events.pop() { ... }
    // Push the result of handle_event to results

    results
}

fn main() {
    println!("=== Pattern Matching Tests ===\n");

    // Test Event handling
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

    // Test handle_click with if let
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

    // Test Point location description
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
        println!("{}: {}", point.describe_location(), point.describe_location());
    }

    // Test TrainingStatus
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

    // Test Message processing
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

    // Test while let with events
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

// Helper trait to add describe_location method to Point
// (In real code, we'd implement this on Point directly)
trait LocationDescriber {
    fn describe_location(&self) -> String;
}

impl LocationDescriber for Point {
    fn describe_location(&self) -> String {
        describe_location(Point { x: self.x, y: self.y })
    }
}

// Bonus Challenge (optional):
// 1. Add more variants to Event (MediaPlay, MediaPause, Scroll, Hover)
// 2. Create a nested enum structure: UI { element: UIElement, event: Event }
// 3. Implement a state machine that transitions between TrainingStatus values
// 4. Add a method to TrainingStatus that returns recommended next actions (enum of actions)
// 5. Implement a function that finds the first Error message in a vector
