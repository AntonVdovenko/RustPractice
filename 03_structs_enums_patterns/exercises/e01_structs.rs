// Exercise 01: Structs
//
// In this exercise, you'll practice:
// - Defining structs with named fields
// - Instantiating structs
// - Implementing methods (impl blocks)
// - Using associated functions
// - Derive macros
//
// Your task: Complete the Rectangle and User structs and their implementations.

// TODO 1: Define a Rectangle struct with width and height fields (both u32)
// Add the #[derive(...)] attribute to support Debug, Clone, and PartialEq

struct Rectangle {
    // TODO: Add fields here
}

// TODO 2: Implement methods for Rectangle
impl Rectangle {
    // Constructor (associated function)
    // Should return a Rectangle with the given width and height
    fn new(width: u32, height: u32) -> Rectangle {
        todo!()
    }

    // Calculate the area
    fn area(&self) -> u32 {
        todo!()
    }

    // Calculate the perimeter
    fn perimeter(&self) -> u32 {
        todo!()
    }

    // Check if the rectangle is a square
    fn is_square(&self) -> bool {
        todo!()
    }

    // Create a square from a side length (associated function)
    fn square(side: u32) -> Rectangle {
        todo!()
    }
}

// TODO 3: Define a User struct with name, age, and email fields
// All should be String except age (which is u32)
// Add appropriate derive macros

struct User {
    // TODO: Add fields here
}

// TODO 4: Implement methods for User
impl User {
    // Constructor
    fn new(name: String, age: u32, email: String) -> User {
        todo!()
    }

    // Check if the user is an adult (age >= 18)
    fn is_adult(&self) -> bool {
        todo!()
    }

    // Get a formatted description (e.g., "Alice (30 years old)")
    fn description(&self) -> String {
        todo!()
    }
}

// TODO 5: Implement a method to create a User from parts (associated function)
impl User {
    fn from_parts(name: &str, age: u32, email: &str) -> User {
        // Hint: Use String::from() to convert &str to String
        todo!()
    }
}

// Test your implementations here
fn main() {
    // Test Rectangle
    println!("=== Rectangle Tests ===");
    let rect = Rectangle::new(10, 5);
    println!("Rectangle: 10 x 5");
    println!("Area: {}", rect.area());           // Should be 50
    println!("Perimeter: {}", rect.perimeter()); // Should be 30
    println!("Is square? {}", rect.is_square()); // Should be false

    let square = Rectangle::square(4);
    println!("\nSquare: 4 x 4");
    println!("Area: {}", square.area());           // Should be 16
    println!("Perimeter: {}", square.perimeter()); // Should be 16
    println!("Is square? {}", square.is_square()); // Should be true

    // Test Debug derive
    println!("\nDebug output: {:?}", square);

    // Test User
    println!("\n=== User Tests ===");
    let user1 = User::new(
        String::from("Alice"),
        30,
        String::from("alice@example.com"),
    );
    println!("Name: {}", user1.description());
    println!("Is adult? {}", user1.is_adult()); // Should be true

    let user2 = User::from_parts("Bob", 16, "bob@example.com");
    println!("Name: {}", user2.description());
    println!("Is adult? {}", user2.is_adult()); // Should be false

    // Test Clone (from #[derive(Clone)])
    let user1_clone = user1.clone();
    println!("\nCloned user: {}", user1_clone.description());

    // Test PartialEq (from #[derive(PartialEq)])
    let user3 = User::new(
        String::from("Alice"),
        30,
        String::from("alice@example.com"),
    );
    println!("user1 == user3? {}", user1 == user3); // Should be true
}

// Bonus Challenge (optional):
// 1. Add a 'scale' method that returns a new Rectangle with dimensions scaled by a factor
// 2. Add an 'intersects' method that checks if two rectangles overlap
// 3. Create a struct for a 3D box with width, height, and depth, with volume() method
