/// Solution 03: Trait Objects and Dynamic Dispatch
///
/// Complete solution demonstrating trait objects, dynamic dispatch,
/// and mixing different types at runtime.

use std::fmt;

// Define Drawable trait
trait Drawable {
    fn draw(&self);
    fn describe(&self) -> String;
}

// Circle struct
#[derive(Clone)]
struct Circle {
    radius: f64,
}

// Rectangle struct
#[derive(Clone)]
struct Rectangle {
    width: f64,
    height: f64,
}

// Triangle struct
#[derive(Clone)]
struct Triangle {
    base: f64,
    height: f64,
}

// Implement Drawable for Circle
impl Drawable for Circle {
    fn draw(&self) {
        println!("Drawing circle with radius {}", self.radius);
    }

    fn describe(&self) -> String {
        format!("Circle with radius {}", self.radius)
    }
}

// Implement Display for Circle
impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.describe())
    }
}

// Implement Drawable for Rectangle
impl Drawable for Rectangle {
    fn draw(&self) {
        println!("Drawing rectangle {}x{}", self.width, self.height);
    }

    fn describe(&self) -> String {
        format!("Rectangle {}x{} (area: {})", self.width, self.height, self.width * self.height)
    }
}

// Implement Display for Rectangle
impl fmt::Display for Rectangle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.describe())
    }
}

// Implement Drawable for Triangle
impl Drawable for Triangle {
    fn draw(&self) {
        println!("Drawing triangle base={}, height={}", self.base, self.height);
    }

    fn describe(&self) -> String {
        let area = 0.5 * self.base * self.height;
        format!("Triangle base={}, height={} (area: {:.1})", self.base, self.height, area)
    }
}

// Implement Display for Triangle
impl fmt::Display for Triangle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.describe())
    }
}

// Static dispatch function
fn draw_it<T: Drawable>(shape: &T) {
    println!("Drawing: {}", shape.describe());
    shape.draw();
}

// Dynamic dispatch function
fn draw_many(shapes: &[&dyn Drawable]) {
    for shape in shapes {
        shape.draw();
    }
}

// Canvas struct that holds trait objects
struct Canvas {
    shapes: Vec<Box<dyn Drawable>>,
    name: String,
}

impl Canvas {
    fn new(name: &str) -> Self {
        Canvas {
            shapes: Vec::new(),
            name: name.to_string(),
        }
    }

    fn add_shape(&mut self, shape: Box<dyn Drawable>) {
        self.shapes.push(shape);
    }

    fn draw_all(&self) {
        println!("--- Canvas: {} ---", self.name);
        for shape in &self.shapes {
            shape.draw();
        }
    }

    fn describe_all(&self) {
        println!("--- Shapes in {}: ---", self.name);
        for shape in &self.shapes {
            println!("  {}", shape.describe());
        }
    }

    fn shape_count(&self) -> usize {
        self.shapes.len()
    }
}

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
    let mut canvas = Canvas::new("My Canvas");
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
    let triangle = Triangle {
        base: 5.0,
        height: 7.0,
    };
    println!("{}", triangle);
}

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
        assert!(description.contains("10"));
        assert!(description.contains("20"));
    }

    #[test]
    fn test_triangle_drawable() {
        let tri = Triangle {
            base: 4.0,
            height: 6.0,
        };
        let description = tri.describe();
        assert!(description.contains("Triangle"));
        assert!(description.contains("4"));
        assert!(description.contains("6"));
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
    fn test_canvas_basic() {
        let mut canvas = Canvas::new("Test Canvas");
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
    fn test_canvas_mixed_shapes() {
        let mut canvas = Canvas::new("Test Canvas");
        canvas.add_shape(Box::new(Circle { radius: 3.0 }));
        canvas.add_shape(Box::new(Rectangle {
            width: 5.0,
            height: 5.0,
        }));
        canvas.add_shape(Box::new(Triangle {
            base: 2.0,
            height: 3.0,
        }));
        assert_eq!(canvas.shape_count(), 3);
    }

    #[test]
    fn test_display_trait_circle() {
        let circle = Circle { radius: 5.0 };
        let display_str = format!("{}", circle);
        assert!(display_str.contains("Circle"));
        assert!(display_str.contains("5"));
    }

    #[test]
    fn test_display_trait_rectangle() {
        let rect = Rectangle {
            width: 10.0,
            height: 20.0,
        };
        let display_str = format!("{}", rect);
        assert!(display_str.contains("Rectangle"));
    }
}
