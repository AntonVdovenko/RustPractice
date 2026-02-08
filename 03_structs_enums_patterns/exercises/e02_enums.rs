// Exercise 02: Enums
//
// In this exercise, you'll practice:
// - Defining enums with different variant types (unit, tuple-like, struct-like)
// - Implementing methods on enums
// - Using match expressions to handle enum variants
//
// Your task: Model shapes (Circle, Rectangle, Triangle) and calculate their areas.

use std::f64::consts::PI;

// TODO 1: Define a Shape enum with three variants:
// - Circle(f64) - contains a radius
// - Rectangle { width: f64, height: f64 } - struct-like variant
// - Triangle(f64, f64, f64) - tuple variant containing three side lengths
//
// Hint: For Triangle, use Heron's formula to calculate area:
// s = (a + b + c) / 2
// area = sqrt(s * (s-a) * (s-b) * (s-c))

enum Shape {
    // TODO: Add variants here
}

// TODO 2: Implement an area() method for Shape
impl Shape {
    fn area(&self) -> f64 {
        match self {
            // TODO: Handle each variant
            // Circle: area = π * r²
            // Rectangle: area = width * height
            // Triangle: Use Heron's formula above
            _ => todo!()
        }
    }

    // Bonus: Implement a perimeter() method
    // Circle: circumference = 2π * r
    // Rectangle: perimeter = 2 * (width + height)
    // Triangle: sum of side lengths
    fn perimeter(&self) -> f64 {
        match self {
            // TODO: Handle each variant
            _ => todo!()
        }
    }

    // Return a description of the shape as a String
    fn describe(&self) -> String {
        match self {
            // TODO: Return descriptions like "Circle with radius 5.0", etc.
            _ => todo!()
        }
    }
}

// TODO 3: Implement a color enum for shapes
// Variants: Red, Green, Blue, Custom(String)
// Add a method to get a color description

enum Color {
    // TODO: Add variants here
}

impl Color {
    fn description(&self) -> String {
        match self {
            // TODO: Return descriptions for each color
            _ => todo!()
        }
    }
}

// TODO 4: Modify Shape to optionally have a color
// Create a new enum or struct that wraps Shape with a color
// For example: ColoredShape { shape: Shape, color: Color }

// You could also modify Shape itself, but let's keep it simple

struct ColoredShape {
    // TODO: Add fields here
}

impl ColoredShape {
    fn new(shape: Shape, color: Color) -> ColoredShape {
        todo!()
    }

    fn full_description(&self) -> String {
        // TODO: Return "Circle with radius 5.0 in Red"
        todo!()
    }

    fn area(&self) -> f64 {
        // Delegate to the shape's area method
        todo!()
    }
}

fn main() {
    println!("=== Shape Tests ===\n");

    // Create some shapes
    let circle = Shape::Circle(5.0);
    let rectangle = Shape::Rectangle {
        width: 4.0,
        height: 6.0,
    };
    let triangle = Shape::Triangle(3.0, 4.0, 5.0); // Right triangle

    // Test areas
    println!("Circle (r=5): area = {:.2}", circle.area()); // Should be ~78.54
    println!(
        "Rectangle (4x6): area = {:.2}",
        rectangle.area()
    ); // Should be 24.0
    println!("Triangle (3,4,5): area = {:.2}", triangle.area()); // Should be 6.0

    // Test perimeters
    println!("\nPerimeters:");
    println!("Circle (r=5): perimeter = {:.2}", circle.perimeter()); // Should be ~31.42
    println!(
        "Rectangle (4x6): perimeter = {:.2}",
        rectangle.perimeter()
    ); // Should be 20.0
    println!(
        "Triangle (3,4,5): perimeter = {:.2}",
        triangle.perimeter()
    ); // Should be 12.0

    // Test descriptions
    println!("\nDescriptions:");
    println!("{}", circle.describe());
    println!("{}", rectangle.describe());
    println!("{}", triangle.describe());

    // Test Color enum
    println!("\n=== Color Tests ===");
    let red = Color::Red;
    let blue = Color::Blue;
    let custom = Color::Custom(String::from("Purple"));

    println!("Red: {}", red.description());
    println!("Blue: {}", blue.description());
    println!("Custom: {}", custom.description());

    // Test ColoredShape
    println!("\n=== ColoredShape Tests ===");
    let red_circle = ColoredShape::new(Shape::Circle(3.0), Color::Red);
    println!("{}", red_circle.full_description());
    println!("Area: {:.2}", red_circle.area());

    let blue_rect = ColoredShape::new(
        Shape::Rectangle {
            width: 2.0,
            height: 8.0,
        },
        Color::Blue,
    );
    println!("{}", blue_rect.full_description());
    println!("Area: {:.2}", blue_rect.area());
}

// Bonus Challenge (optional):
// 1. Add a method to find the "largest" shape (by area) from a vector of shapes
// 2. Add support for more shapes: Ellipse, Polygon, etc.
// 3. Add a method to check if a shape is "valid" (e.g., triangle inequality for Triangle)
// 4. Implement a Display trait for Shape (allows println!("{}", shape) instead of {:?})
