// Exercise 1: Box<T> — Recursive Types and Trait Objects
//
// Learning Goals:
// 1. Use Box to define recursive types (linked list, binary tree)
// 2. Use Box for trait objects to work with different types polymorphically
// 3. Understand when Box is necessary vs optional
//
// Context for Python ML Engineers:
// Python doesn't have recursive type issues because everything is on the heap
// and types are checked at runtime. Rust requires compile-time type sizes.
// Box solves this by providing a fixed-size pointer to heap-allocated data.

// Part 1: Recursive Linked List
// ==============================
// A linked list node cannot directly contain another Node because that would
// be infinite size. But it can contain a Box<Node>.

#[derive(Debug)]
enum List<T> {
    Cons(T, Box<List<T>>),
    Nil,
}

impl<T> List<T> {
    fn push(self, value: T) -> List<T> {
        List::Cons(value, Box::new(self))
    }

    fn head(&self) -> Option<&T> {
        match self {
            List::Cons(value, _) => Some(value),
            List::Nil => None,
        }
    }

    fn len(&self) -> usize {
        match self {
            List::Cons(_, tail) => 1 + tail.len(),
            List::Nil => 0,
        }
    }
}

// Part 2: Binary Search Tree
// ===========================

#[derive(Debug)]
struct TreeNode<T: Ord> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

impl<T: Ord> TreeNode<T> {
    fn new(value: T) -> Self {
        TreeNode {
            value,
            left: None,
            right: None,
        }
    }

    // Insert a value into the tree
    fn insert(&mut self, value: T) {
        if value < self.value {
            match &mut self.left {
                None => self.left = Some(Box::new(TreeNode::new(value))),
                Some(left) => left.insert(value),
            }
        } else if value > self.value {
            match &mut self.right {
                None => self.right = Some(Box::new(TreeNode::new(value))),
                Some(right) => right.insert(value),
            }
        }
        // Ignore duplicates
    }

    // In-order traversal (left, root, right) — produces sorted order
    fn inorder(&self, result: &mut Vec<&T>) {
        if let Some(left) = &self.left {
            left.inorder(result);
        }
        result.push(&self.value);
        if let Some(right) = &self.right {
            right.inorder(result);
        }
    }

    fn search(&self, target: &T) -> bool {
        if target == &self.value {
            true
        } else if target < &self.value {
            self.left.as_ref().map_or(false, |left| left.search(target))
        } else {
            self.right.as_ref().map_or(false, |right| right.search(target))
        }
    }
}

// Part 3: Trait Objects
// ======================
// Box<dyn Trait> allows you to store different types that implement the trait
// This is Rust's version of polymorphism (similar to Python's duck typing)

trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String;
}

struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn describe(&self) -> String {
        format!("Circle with radius {}", self.radius)
    }
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn describe(&self) -> String {
        format!("Rectangle {}x{}", self.width, self.height)
    }
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }

    fn describe(&self) -> String {
        format!("Triangle with base {} and height {}", self.base, self.height)
    }
}

// Function that works with any Shape via trait object
fn print_shape_info(shape: &dyn Shape) {
    println!("Shape: {}", shape.describe());
    println!("Area: {:.2}", shape.area());
}

// Function that takes ownership of boxed shapes (different concrete types)
fn total_area(shapes: Vec<Box<dyn Shape>>) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    println!("=== Part 1: Linked List ===\n");

    let list = List::Nil
        .push(3)
        .push(2)
        .push(1);

    println!("List: {:?}", list);
    println!("Head: {:?}", list.head());
    println!("Length: {}\n", list.len());

    println!("=== Part 2: Binary Search Tree ===\n");

    let mut tree = TreeNode::new(5);
    tree.insert(3);
    tree.insert(7);
    tree.insert(1);
    tree.insert(4);
    tree.insert(6);
    tree.insert(9);

    println!("Tree structure:\n{:#?}\n", tree);

    let mut sorted = Vec::new();
    tree.inorder(&mut sorted);
    println!("In-order traversal: {:?}", sorted);

    println!("Search for 4: {}", tree.search(&4));
    println!("Search for 8: {}\n", tree.search(&8));

    println!("=== Part 3: Trait Objects ===\n");

    // Static dispatch: concrete types known at compile time
    let circle = Circle { radius: 3.0 };
    let rectangle = Rectangle { width: 4.0, height: 5.0 };
    let triangle = Triangle { base: 6.0, height: 4.0 };

    print_shape_info(&circle);
    println!();
    print_shape_info(&rectangle);
    println!();
    print_shape_info(&triangle);
    println!();

    // Dynamic dispatch: trait objects in a vector
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.0 }),
        Box::new(Rectangle { width: 3.0, height: 4.0 }),
        Box::new(Triangle { base: 5.0, height: 3.0 }),
    ];

    println!("=== All Shapes ===");
    for shape in &shapes {
        println!("{}", shape.describe());
    }

    println!("\nTotal area: {:.2}", total_area(shapes));
}

// CHALLENGE EXERCISES:
//
// 1. Add a `pop` method to List that removes and returns the head element:
//    fn pop(self) -> (Option<T>, List<T>)
//
// 2. Implement a method to flatten a List into a Vec:
//    fn to_vec(self) -> Vec<T>
//
// 3. Add a `contains` method to TreeNode that searches for a value:
//    fn contains(&self, target: &T) -> bool
//
// 4. Create a new `Square` struct implementing Shape and add it to the shapes vector
//
// 5. Add a `max_height` field to Shape trait and implement it for all shapes.
//    Hint: Use trait bounds like `Self: Sized` if needed.
