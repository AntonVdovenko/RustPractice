/// Exercise 03: Trait Objects and Dynamic Dispatch
///
/// In this exercise, you'll explore the difference between static and dynamic dispatch
/// by using trait objects (&dyn Trait and Box<dyn Trait>).
///
/// Tasks:
/// 1. Define a Drawable trait
/// 2. Create multiple types that implement Drawable
/// 3. Use &dyn Trait references in a slice/vector
/// 4. Compare static vs dynamic dispatch
/// 5. Understand when to use trait objects
///
/// Run with: rustc e03_trait_objects.rs && ./e03_trait_objects

use std::fmt;

// TODO: Define a Drawable trait with methods:
//   - fn draw(&self);
//   - fn describe(&self) -> String;

// TODO: Create a Circle struct
//   - radius: f64

// TODO: Create a Rectangle struct
//   - width: f64
//   - height: f64

// TODO: Create a Triangle struct
//   - base: f64
//   - height: f64

// TODO: Implement Drawable for each shape

// TODO: Implement Display for each shape (for pretty printing)

// CHALLENGE: Create a Canvas struct that:
//   - Holds a Vec<Box<dyn Drawable>>
//   - Has an add_shape() method
//   - Has a draw_all() method that draws all shapes
//   - Has a describe_all() method that prints descriptions
//
// This is a real-world example of dynamic dispatch in action!

// BONUS: Add a count_by_type() method that returns how many of each type
// Hint: You'll need to add type IDs or use a separate tracking system

fn main() {
    println!("=== Static Dispatch vs Dynamic Dispatch ===\n");

    let circle = Circle { radius: 5.0 };
    let rectangle = Rectangle {
        width: 10.0,
        height: 20.0,
    };

    println!("=== Drawing Individual Shapes (Static Dispatch) ===");
    draw_it(&circle);
    draw_it(&rectangle);

    println!("\n=== Drawing with Trait Objects (Dynamic Dispatch) ===");
    let shapes: Vec<&dyn Drawable> = vec![&circle, &rectangle];
    draw_many(&shapes);

    println!("\n=== Canvas with Multiple Shape Types ===");
    let mut canvas = Canvas::new();
    canvas.add_shape(Box::new(Circle { radius: 3.0 }));
    canvas.add_shape(Box::new(Rectangle {
        width: 5.0,
        height: 8.0,
    }));
    canvas.add_shape(Box::new(Triangle {
        base: 4.0,
        height: 6.0,
    }));
    canvas.add_shape(Box::new(Circle { radius: 2.5 }));

    println!("\nCanvas contains:");
    canvas.draw_all();

    println!("\n=== Shape Descriptions ===");
    canvas.describe_all();

    println!("\n=== Display Formatting ===");
    println!("{}", circle);
    println!("{}", rectangle);
}

// Static dispatch function - works with any type implementing Drawable
fn draw_it<T: Drawable>(shape: &T) {
    println!("Drawing: {}", shape.describe());
    shape.draw();
}

// Dynamic dispatch function - works with trait objects
fn draw_many(shapes: &[&dyn Drawable]) {
    for shape in shapes {
        shape.draw();
    }
}

// Run tests with: rustc --test e03_trait_objects.rs && ./e03_trait_objects
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_drawable() {
        let circle = Circle { radius: 5.0 };
        let description = circle.describe();
        assert!(description.contains("Circle"));
        assert!(description.contains("5"));
    }

    #[test]
    fn test_rectangle_drawable() {
        let rect = Rectangle {
            width: 10.0,
            height: 20.0,
        };
        let description = rect.describe();
        assert!(description.contains("Rectangle"));
    }

    #[test]
    fn test_trait_object_creation() {
        let circle: Box<dyn Drawable> = Box::new(Circle { radius: 5.0 });
        let rect: Box<dyn Drawable> = Box::new(Rectangle {
            width: 10.0,
            height: 20.0,
        });

        let shapes: Vec<Box<dyn Drawable>> = vec![circle, rect];
        assert_eq!(shapes.len(), 2);
    }

    #[test]
    fn test_canvas() {
        let mut canvas = Canvas::new();
        assert_eq!(canvas.shape_count(), 0);

        canvas.add_shape(Box::new(Circle { radius: 3.0 }));
        assert_eq!(canvas.shape_count(), 1);

        canvas.add_shape(Box::new(Rectangle {
            width: 5.0,
            height: 5.0,
        }));
        assert_eq!(canvas.shape_count(), 2);
    }

    #[test]
    fn test_display_trait() {
        let circle = Circle { radius: 5.0 };
        let display_str = format!("{}", circle);
        assert!(display_str.contains("Circle"));
    }
}
