// Solution 01: Structs
//
// This solution demonstrates:
// - Defining structs with proper field organization
// - Implementing methods with different forms of self
// - Using associated functions as constructors
// - Leveraging derive macros for common traits

#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }

    fn is_square(&self) -> bool {
        self.width == self.height
    }

    fn square(side: u32) -> Rectangle {
        Rectangle {
            width: side,
            height: side,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
    email: String,
}

impl User {
    fn new(name: String, age: u32, email: String) -> User {
        User { name, age, email }
    }

    fn is_adult(&self) -> bool {
        self.age >= 18
    }

    fn description(&self) -> String {
        format!("{} ({} years old)", self.name, self.age)
    }
}

impl User {
    fn from_parts(name: &str, age: u32, email: &str) -> User {
        User {
            name: String::from(name),
            age,
            email: String::from(email),
        }
    }
}

fn main() {
    println!("=== Rectangle Tests ===");
    let rect = Rectangle::new(10, 5);
    println!("Rectangle: 10 x 5");
    println!("Area: {}", rect.area());           // 50
    println!("Perimeter: {}", rect.perimeter()); // 30
    println!("Is square? {}", rect.is_square()); // false

    let square = Rectangle::square(4);
    println!("\nSquare: 4 x 4");
    println!("Area: {}", square.area());           // 16
    println!("Perimeter: {}", square.perimeter()); // 16
    println!("Is square? {}", square.is_square()); // true

    println!("\nDebug output: {:?}", square);

    println!("\n=== User Tests ===");
    let user1 = User::new(
        String::from("Alice"),
        30,
        String::from("alice@example.com"),
    );
    println!("Name: {}", user1.description());
    println!("Is adult? {}", user1.is_adult()); // true

    let user2 = User::from_parts("Bob", 16, "bob@example.com");
    println!("Name: {}", user2.description());
    println!("Is adult? {}", user2.is_adult()); // false

    let user1_clone = user1.clone();
    println!("\nCloned user: {}", user1_clone.description());

    let user3 = User::new(
        String::from("Alice"),
        30,
        String::from("alice@example.com"),
    );
    println!("user1 == user3? {}", user1 == user3); // true
}
