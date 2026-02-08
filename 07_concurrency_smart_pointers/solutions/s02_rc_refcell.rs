// Solution 2: Rc<RefCell<T>> — Complete Working Examples

use std::rc::Rc;
use std::cell::RefCell;
use std::collections::{VecDeque, HashSet, HashMap};
use std::fmt;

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

    fn find_path(start: &NodePtr, goal: &NodePtr) -> Option<Vec<String>> {
        let mut queue: VecDeque<NodePtr> = VecDeque::new();
        let mut visited: HashSet<usize> = HashSet::new();
        let mut parent: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();

        queue.push_back(Rc::clone(start));
        visited.insert(start.borrow().id);

        while let Some(current) = queue.pop_front() {
            let current_id = current.borrow().id;
            let goal_id = goal.borrow().id;

            if current_id == goal_id {
                // Reconstruct path
                let mut path = vec![goal.borrow().label.clone()];
                let mut current_id = goal_id;

                while let Some(&parent_id) = parent.get(&current_id) {
                    // Find node with parent_id (simplified - in real code, track nodes)
                    let label = format!("Node({})", parent_id);
                    path.push(label);
                    current_id = parent_id;
                }

                path.reverse();
                return Some(path);
            }

            for neighbor in &current.borrow().neighbors {
                let neighbor_id = neighbor.borrow().id;
                if !visited.contains(&neighbor_id) {
                    visited.insert(neighbor_id);
                    parent.insert(neighbor_id, current_id);
                    queue.push_back(Rc::clone(neighbor));
                }
            }
        }

        None
    }

    fn remove_neighbor(self_ptr: &NodePtr, to_remove_id: usize) {
        let mut node = self_ptr.borrow_mut();
        node.neighbors.retain(|n| n.borrow().id != to_remove_id);
    }
}

// Observer pattern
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

    fn clear_observers(&self) {
        self.listeners.borrow_mut().clear();
    }
}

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

// Shared counter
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

// LinkedListNode with mutable next pointer
struct LinkedListNode<T> {
    value: T,
    next: RefCell<Option<Rc<LinkedListNode<T>>>>,
}

impl<T> LinkedListNode<T> {
    fn new(value: T) -> Rc<Self> {
        Rc::new(LinkedListNode {
            value,
            next: RefCell::new(None),
        })
    }

    fn set_next(self_ptr: &Rc<Self>, next: Rc<LinkedListNode<T>>) {
        *self_ptr.next.borrow_mut() = Some(next);
    }

    fn get_next(self_ptr: &Rc<Self>) -> Option<Rc<LinkedListNode<T>>> {
        self_ptr.next.borrow().clone()
    }
}

fn main() {
    println!("=== Part 1: Shared Graph Nodes ===\n");

    let alice = Node::new(1, "Alice");
    let bob = Node::new(2, "Bob");
    let charlie = Node::new(3, "Charlie");

    Node::add_neighbor(&alice, &bob);
    Node::add_neighbor(&alice, &charlie);
    Node::add_neighbor(&bob, &charlie);

    println!("Alice ({} neighbors):", Node::neighbor_count(&alice));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&alice));

    println!("Bob ({} neighbors):", Node::neighbor_count(&bob));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&bob));

    Node::add_neighbor(&bob, &alice);
    println!("After Bob adds Alice as neighbor:");
    println!("Bob ({} neighbors):", Node::neighbor_count(&bob));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&bob));

    // Remove neighbor
    Node::remove_neighbor(&bob, alice.borrow().id);
    println!("After removing Alice from Bob's neighbors:");
    println!("Bob ({} neighbors):", Node::neighbor_count(&bob));
    println!("  Neighbors: {:?}\n", Node::list_neighbors(&bob));

    println!("=== Part 2: Observer Pattern ===\n");

    let subject = Subject::new();

    subject.attach_observer(Rc::new(TextLogger));
    subject.attach_observer(Rc::new(UppercaseLogger));

    println!("Setting state to 'hello':");
    subject.set_state("hello".to_string());

    println!("\nSetting state to 'rust is awesome':");
    subject.set_state("rust is awesome".to_string());

    println!("\nClearing observers and setting new state:");
    subject.clear_observers();
    subject.set_state("no listeners left".to_string());

    println!("\nCurrent state: {}\n", subject.get_state());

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

    println!("=== Part 4: LinkedListNode ===\n");

    let node1 = LinkedListNode::new(1);
    let node2 = LinkedListNode::new(2);
    let node3 = LinkedListNode::new(3);

    LinkedListNode::set_next(&node1, Rc::clone(&node2));
    LinkedListNode::set_next(&node2, Rc::clone(&node3));

    println!("LinkedList: 1 -> 2 -> 3");
    println!("node1.value: {}", node1.value);
    if let Some(next) = LinkedListNode::get_next(&node1) {
        println!("node1.next.value: {}", next.value);
    }
}
