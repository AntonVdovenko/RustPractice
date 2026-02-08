// Solution 02: Enums
//
// Demonstrates enum variants with different data types,
// methods on enums, and exhaustive pattern matching.

use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => PI * r * r,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle(a, b, c) => {
                // Heron's formula
                let s = (a + b + c) / 2.0;
                let area_squared = s * (s - a) * (s - b) * (s - c);
                if area_squared < 0.0 {
                    0.0 // Invalid triangle
                } else {
                    area_squared.sqrt()
                }
            }
        }
    }

    fn perimeter(&self) -> f64 {
        match self {
            Shape::Circle(r) => 2.0 * PI * r,
            Shape::Rectangle { width, height } => 2.0 * (width + height),
            Shape::Triangle(a, b, c) => a + b + c,
        }
    }

    fn describe(&self) -> String {
        match self {
            Shape::Circle(r) => format!("Circle with radius {}", r),
            Shape::Rectangle { width, height } => {
                format!("Rectangle {} x {}", width, height)
            }
            Shape::Triangle(a, b, c) => format!("Triangle with sides {}, {}, {}", a, b, c),
        }
    }
}

enum Color {
    Red,
    Green,
    Blue,
    Custom(String),
}

impl Color {
    fn description(&self) -> String {
        match self {
            Color::Red => String::from("Red"),
            Color::Green => String::from("Green"),
            Color::Blue => String::from("Blue"),
            Color::Custom(name) => format!("Custom: {}", name),
        }
    }
}

struct ColoredShape {
    shape: Shape,
    color: Color,
}

impl ColoredShape {
    fn new(shape: Shape, color: Color) -> ColoredShape {
        ColoredShape { shape, color }
    }

    fn full_description(&self) -> String {
        format!("{} in {}", self.shape.describe(), self.color.description())
    }

    fn area(&self) -> f64 {
        self.shape.area()
    }
}

fn main() {
    println!("=== Shape Tests ===\n");

    let circle = Shape::Circle(5.0);
    let rectangle = Shape::Rectangle {
        width: 4.0,
        height: 6.0,
    };
    let triangle = Shape::Triangle(3.0, 4.0, 5.0);

    println!("Circle (r=5): area = {:.2}", circle.area());
    println!("Rectangle (4x6): area = {:.2}", rectangle.area());
    println!("Triangle (3,4,5): area = {:.2}", triangle.area());

    println!("\nPerimeters:");
    println!("Circle (r=5): perimeter = {:.2}", circle.perimeter());
    println!("Rectangle (4x6): perimeter = {:.2}", rectangle.perimeter());
    println!("Triangle (3,4,5): perimeter = {:.2}", triangle.perimeter());

    println!("\nDescriptions:");
    println!("{}", circle.describe());
    println!("{}", rectangle.describe());
    println!("{}", triangle.describe());

    println!("\n=== Color Tests ===");
    let red = Color::Red;
    let blue = Color::Blue;
    let custom = Color::Custom(String::from("Purple"));

    println!("Red: {}", red.description());
    println!("Blue: {}", blue.description());
    println!("Custom: {}", custom.description());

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
