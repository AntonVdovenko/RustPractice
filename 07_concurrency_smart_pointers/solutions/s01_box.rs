// Solution 1: Box<T> — Complete Working Examples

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

    fn pop(self) -> (Option<T>, List<T>) {
        match self {
            List::Cons(value, tail) => (Some(value), *tail),
            List::Nil => (None, List::Nil),
        }
    }

    fn to_vec(self) -> Vec<T> {
        let mut result = Vec::new();
        let mut current = self;
        loop {
            match current {
                List::Cons(value, tail) => {
                    result.push(value);
                    current = *tail;
                }
                List::Nil => break,
            }
        }
        result.reverse();
        result
    }
}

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
    }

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

    fn contains(&self, target: &T) -> bool {
        self.search(target)
    }
}

trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String;
    fn max_height(&self) -> f64;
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

    fn max_height(&self) -> f64 {
        self.radius * 2.0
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

    fn max_height(&self) -> f64 {
        self.height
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

    fn max_height(&self) -> f64 {
        self.height
    }
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }

    fn describe(&self) -> String {
        format!("Square with side {}", self.side)
    }

    fn max_height(&self) -> f64 {
        self.side
    }
}

fn print_shape_info(shape: &dyn Shape) {
    println!("Shape: {}", shape.describe());
    println!("Area: {:.2}", shape.area());
    println!("Max height: {:.2}", shape.max_height());
}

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
    println!("Length: {}", list.len());

    // Pop example
    let (head, tail) = list.pop();
    println!("After pop: head={:?}, tail={:?}\n", head, tail);

    // To vec example
    let list2 = List::Nil
        .push(5)
        .push(4)
        .push(3)
        .push(2)
        .push(1);
    let vec = list2.to_vec();
    println!("List as Vec: {:?}\n", vec);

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
    println!("Search for 8: {}", tree.search(&8));
    println!("Contains 4: {}", tree.contains(&4));
    println!("Contains 8: {}\n", tree.contains(&8));

    println!("=== Part 3: Trait Objects ===\n");

    let circle = Circle { radius: 3.0 };
    let rectangle = Rectangle { width: 4.0, height: 5.0 };
    let triangle = Triangle { base: 6.0, height: 4.0 };

    print_shape_info(&circle);
    println!();
    print_shape_info(&rectangle);
    println!();
    print_shape_info(&triangle);
    println!();

    // With Square
    let square = Square { side: 5.0 };
    print_shape_info(&square);
    println!();

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.0 }),
        Box::new(Rectangle { width: 3.0, height: 4.0 }),
        Box::new(Triangle { base: 5.0, height: 3.0 }),
        Box::new(Square { side: 4.0 }),
    ];

    println!("=== All Shapes ===");
    for shape in &shapes {
        println!("{}", shape.describe());
    }

    println!("\nTotal area: {:.2}", total_area(shapes));
}
