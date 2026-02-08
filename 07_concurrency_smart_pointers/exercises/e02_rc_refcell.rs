// Exercise 2: Rc<RefCell<T>> — Shared Mutable State in Single-threaded Contexts
//
// Learning Goals:
// 1. Understand interior mutability (RefCell)
// 2. Combine Rc with RefCell for shared mutable data
// 3. Build shared graph/tree structures
// 4. Implement observer pattern (listeners)
//
// Context for Python ML Engineers:
// In Python, objects are mutable by default and you can have multiple references
// that all see the same mutations. Rc<RefCell<T>> gives you the same behavior in Rust.
// This is ONLY single-threaded — for multi-threaded, use Arc<Mutex<T>>.

use std::rc::Rc;
use std::cell::RefCell;
use std::fmt;

// ============================================================================
// Part 1: Graph with Shared Nodes
// ============================================================================
//
// Build a directed graph where multiple nodes can reference the same node,
// and any node can modify its neighbors list.

type NodePtr = Rc<RefCell<Node>>;

#[derive(Clone)]
struct Node {
    id: usize,
    label: String,
    neighbors: Vec<NodePtr>,
}

impl Node {
    fn new(id: usize, label: impl Into<String>) -> NodePtr {
        Rc::new(RefCell::new(Node {
            id,
            label: label.into(),
            neighbors: Vec::new(),
        }))
    }

    // Add a neighbor edge from this node to another
    fn add_neighbor(self_ptr: &NodePtr, neighbor: &NodePtr) {
        self_ptr.borrow_mut().neighbors.push(Rc::clone(neighbor));
    }

    fn get_label(node: &NodePtr) -> String {
        node.borrow().label.clone()
    }

    fn neighbor_count(node: &NodePtr) -> usize {
        node.borrow().neighbors.len()
    }

    fn list_neighbors(node: &NodePtr) -> Vec<String> {
        node.borrow()
            .neighbors
            .iter()
            .map(|n| n.borrow().label.clone())
            .collect()
    }
}

// ============================================================================
// Part 2: Observer Pattern (Subject-Listener)
// ============================================================================
//
// Implement a shared state that notifies multiple listeners when it changes.
// Like a Model-View pattern where multiple views listen to the same model.

trait Observer {
    fn update(&self, message: &str);
}

#[derive(Clone)]
struct Subject {
    state: Rc<RefCell<String>>,
    listeners: Rc<RefCell<Vec<Rc<dyn Observer>>>>,
}

impl Subject {
    fn new() -> Self {
        Subject {
            state: Rc::new(RefCell::new(String::new())),
            listeners: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn set_state(&self, new_state: String) {
        *self.state.borrow_mut() = new_state.clone();
        self.notify_observers(&new_state);
    }

    fn get_state(&self) -> String {
        self.state.borrow().clone()
    }

    fn attach_observer(&self, observer: Rc<dyn Observer>) {
        self.listeners.borrow_mut().push(observer);
    }

    fn notify_observers(&self, message: &str) {
        for observer in self.listeners.borrow().iter() {
            observer.update(message);
        }
    }
}

// Concrete observer
struct TextLogger;

impl Observer for TextLogger {
    fn update(&self, message: &str) {
        println!("  [TextLogger] State changed: {}", message);
    }
}

struct UppercaseLogger;

impl Observer for UppercaseLogger {
    fn update(&self, message: &str) {
        println!("  [UppercaseLogger] State changed: {}", message.to_uppercase());
    }
}

// ============================================================================
// Part 3: Shared Node Counter (Demonstrating Rc<RefCell<T>> pattern)
// ============================================================================
//
// A shared counter that multiple owners can increment.

struct SharedCounter {
    count: Rc<RefCell<i32>>,
}

impl SharedCounter {
    fn new() -> Self {
        SharedCounter {
            count: Rc::new(RefCell::new(0)),
        }
    }

    fn increment(&self) {
        *self.count.borrow_mut() += 1;
    }

    fn get(&self) -> i32 {
        *self.count.borrow()
    }

    // Clone for sharing
    fn clone_shared(&self) -> SharedCounter {
        SharedCounter {
            count: Rc::clone(&self.count),
        }
    }
}

impl fmt::Debug for SharedCounter {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "SharedCounter({})", self.get())
    }
}

// ============================================================================
// Part 4: Tree with Parent Pointers (Demonstrating cycles with Rc<RefCell<T>>)
// ============================================================================
//
// A tree where nodes can reference their children AND parents.
// In languages without Rc, this would cause ownership issues.

struct TreeNode {
    value: i32,
    children: RefCell<Vec<Rc<TreeNode>>>,
    parent: RefCell<Option<std::ptr::NonNull<TreeNode>>>,  // Unsafe but necessary for cycles
}

impl TreeNode {
    fn new(value: i32) -> Rc<Self> {
        Rc::new(TreeNode {
            value,
            children: RefCell::new(Vec::new()),
            parent: RefCell::new(None),
        })
    }

    fn add_child(parent: &Rc<TreeNode>, child: &Rc<TreeNode>) {
        parent.children.borrow_mut().push(Rc::clone(child));
    }
}

// ============================================================================
// Main Demo
// ============================================================================

fn main() {
    println!("=== Part 1: Shared Graph Nodes ===\n");

    let alice = Node::new(1, "Alice");
    let bob = Node::new(2, "Bob");
    let charlie = Node::new(3, "Charlie");

    // Create edges
    Node::add_neighbor(&alice, &bob);
    Node::add_neighbor(&alice, &charlie);
    Node::add_neighbor(&bob, &charlie);

    println!("Alice ({} neighbors):", Node::neighbor_count(&alice));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&alice));

    println!("Bob ({} neighbors):", Node::neighbor_count(&bob));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&bob));

    // Now alice modifies bob's neighbors
    Node::add_neighbor(&bob, &alice);
    println!("After Bob adds Alice as neighbor:");
    println!("Bob ({} neighbors):", Node::neighbor_count(&bob));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&bob));

    // ========================================================================
    println!("=== Part 2: Observer Pattern ===\n");

    let subject = Subject::new();

    // Attach observers
    subject.attach_observer(Rc::new(TextLogger));
    subject.attach_observer(Rc::new(UppercaseLogger));

    println!("Setting state to 'hello':");
    subject.set_state("hello".to_string());

    println!("\nSetting state to 'rust is awesome':");
    subject.set_state("rust is awesome".to_string());

    println!("\nCurrent state: {}\n", subject.get_state());

    // ========================================================================
    println!("=== Part 3: Shared Counter ===\n");

    let counter = SharedCounter::new();
    let counter2 = counter.clone_shared();
    let counter3 = counter.clone_shared();

    println!("Initial: {:?}", counter);

    counter.increment();
    println!("After counter.increment(): {:?}", counter2);

    counter2.increment();
    counter3.increment();
    println!("After counter2.increment() and counter3.increment(): {:?}", counter);

    println!("\nFinal value: {}\n", counter.get());

    // ========================================================================
    println!("=== Part 4: Tree with Children ===\n");

    let root = TreeNode::new(1);
    let child1 = TreeNode::new(2);
    let child2 = TreeNode::new(3);
    let grandchild = TreeNode::new(4);

    TreeNode::add_child(&root, &child1);
    TreeNode::add_child(&root, &child2);
    TreeNode::add_child(&child1, &grandchild);

    println!("Root has {} children", root.children.borrow().len());
    println!("Child1 has {} children", child1.children.borrow().len());
}

// CHALLENGE EXERCISES:
//
// 1. Add a method to Node to find a path between two nodes using BFS:
//    fn find_path(start: &NodePtr, goal: &NodePtr) -> Option<Vec<String>>
//    (Hint: You'll need to track visited nodes to avoid cycles)
//
// 2. Implement a `remove_neighbor` method that removes an edge:
//    fn remove_neighbor(node_ptr: &NodePtr, to_remove_id: usize)
//
// 3. Modify SharedCounter to panic if you try to borrow_mut while a borrow is active:
//    counter.borrow() should succeed
//    counter.borrow_mut() while active borrow should panic
//    This demonstrates runtime borrow checking!
//
// 4. Add a method to Subject that removes all observers:
//    fn clear_observers(&self)
//
// 5. Create a `LinkedListNode` using Rc<RefCell<T>> where you can modify
//    the next pointer even through an immutable reference.
