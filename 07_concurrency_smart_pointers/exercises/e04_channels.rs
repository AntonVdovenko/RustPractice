// Exercise 4: Channels — Message Passing Between Threads
//
// Learning Goals:
// 1. Use mpsc::channel for producer-consumer patterns
// 2. Clone transmitters for multiple producers
// 3. Iterate over received messages
// 4. Understand channel semantics (unbuffered vs buffered)
//
// Context for Python ML Engineers:
// Python's queue.Queue is similar to Rust channels. The key difference:
// Rust's compiler enforces that you can only access data after it's sent.
// This prevents accidental sharing of mutable state.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

// ============================================================================
// Part 1: Basic Channel (Producer-Consumer)
// ============================================================================

fn basic_channel() {
    println!("=== Part 1: Basic Channel ===\n");

    let (tx, rx) = mpsc::channel();  // tx = transmitter, rx = receiver

    thread::spawn(move || {
        let messages = vec!["hello", "from", "the", "thread"];

        for msg in messages {
            println!("  Sending: {}", msg);
            tx.send(msg).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    // Receive messages
    while let Ok(msg) = rx.recv() {
        println!("Main received: {}", msg);
    }
    println!();
}

// ============================================================================
// Part 2: Multiple Producers, Single Consumer
// ============================================================================

fn multiple_producers() {
    println!("=== Part 2: Multiple Producers ===\n");

    let (tx, rx) = mpsc::channel();

    // Producer 1
    let tx1 = tx.clone();
    thread::spawn(move || {
        for i in 0..3 {
            let msg = format!("Producer 1 message {}", i);
            tx1.send(msg).unwrap();
            thread::sleep(Duration::from_millis(150));
        }
    });

    // Producer 2
    let tx2 = tx.clone();
    thread::spawn(move || {
        for i in 0..3 {
            let msg = format!("Producer 2 message {}", i);
            tx2.send(msg).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    // Drop the original transmitter so rx knows when all threads are done
    drop(tx);

    // Consumer
    println!("Consumer receiving messages:");
    for msg in rx {
        println!("  Received: {}", msg);
    }
    println!();
}

// ============================================================================
// Part 3: Work Distribution (Producer sends work items)
// ============================================================================

struct WorkItem {
    id: usize,
    data: Vec<i32>,
}

fn process_work_item(item: WorkItem) -> (usize, i32) {
    // Simulate work (like processing a batch of data)
    let sum: i32 = item.data.iter().sum();
    thread::sleep(Duration::from_millis(100));
    (item.id, sum)
}

fn work_distribution() {
    println!("=== Part 3: Work Distribution ===\n");

    let (tx, rx) = mpsc::channel();

    // Producer: create work items
    thread::spawn(move || {
        for i in 0..4 {
            let item = WorkItem {
                id: i,
                data: vec![1, 2, 3, 4, 5],
            };
            println!("  Sending work item {}", i);
            tx.send(item).unwrap();
        }
    });

    // Consumer: process work items
    println!("Processing work items:");
    for item in rx {
        let (id, result) = process_work_item(item);
        println!("  Processed item {}: sum = {}", id, result);
    }
    println!();
}

// ============================================================================
// Part 4: Pipeline (Multiple Stages)
// ============================================================================
// Stage 1 produces data -> Stage 2 processes -> Stage 3 consumes

fn pipeline() {
    println!("=== Part 4: Pipeline ===\n");

    // Stage 1 -> Stage 2
    let (tx1, rx1) = mpsc::channel();

    // Stage 2 -> Stage 3
    let (tx2, rx2) = mpsc::channel();

    // Stage 1: Generate numbers
    thread::spawn(move || {
        for i in 1..=5 {
            println!("  Stage 1: generating {}", i);
            tx1.send(i).unwrap();
            thread::sleep(Duration::from_millis(50));
        }
    });

    // Stage 2: Square and pass along
    thread::spawn(move || {
        for val in rx1 {
            let squared = val * val;
            println!("  Stage 2: {} -> {}", val, squared);
            tx2.send(squared).unwrap();
            thread::sleep(Duration::from_millis(75));
        }
    });

    // Stage 3: Consume
    println!("Stage 3 consuming:");
    for val in rx2 {
        println!("  Received: {}", val);
    }
    println!();
}

// ============================================================================
// Part 5: Synchronous Channel (Bounded Queue)
// ============================================================================

fn sync_channel() {
    println!("=== Part 5: Synchronous (Buffered) Channel ===\n");

    let (tx, rx) = mpsc::sync_channel(2);  // Buffer size = 2

    thread::spawn(move || {
        for i in 0..5 {
            println!("  Sending message {}", i);
            tx.send(i).unwrap();
            println!("    Message {} sent", i);
        }
    });

    thread::sleep(Duration::from_secs(1));  // Let sender get ahead

    println!("Main receiving:");
    while let Ok(val) = rx.recv() {
        println!("  Received: {}", val);
        thread::sleep(Duration::from_millis(100));
    }
    println!();
}

// ============================================================================
// Part 6: Non-blocking Receive (try_recv)
// ============================================================================

fn non_blocking_receive() {
    println!("=== Part 6: Non-blocking Receive ===\n");

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for i in 0..3 {
            thread::sleep(Duration::from_millis(200));
            tx.send(i).unwrap();
        }
    });

    println!("Main checking for messages without blocking:");
    for _ in 0..10 {
        match rx.try_recv() {
            Ok(val) => println!("  Received: {}", val),
            Err(_) => println!("  No message available"),
        }
        thread::sleep(Duration::from_millis(100));
    }
    println!();
}

// ============================================================================
// Part 7: Bidirectional Communication
// ============================================================================

fn bidirectional() {
    println!("=== Part 7: Bidirectional Communication ===\n");

    let (tx_main, rx_main) = mpsc::channel();  // Main -> Thread
    let (tx_thread, rx_thread) = mpsc::channel();  // Thread -> Main

    thread::spawn(move || {
        // Receive from main
        if let Ok(msg) = rx_main.recv() {
            println!("  Thread received: {}", msg);
            let response = format!("Response to: {}", msg);
            tx_thread.send(response).unwrap();
        }
    });

    // Send to thread
    println!("Main sending: Hello Thread");
    tx_main.send("Hello Thread".to_string()).unwrap();

    // Receive from thread
    if let Ok(response) = rx_thread.recv() {
        println!("Main received: {}", response);
    }
    println!();
}

// ============================================================================
// Part 8: Fan-out (One Producer -> Many Consumers via Threading)
// ============================================================================

fn fan_out() {
    println!("=== Part 8: Fan-out Pattern ===\n");

    let (tx, rx) = mpsc::channel();
    let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));

    // Producer
    thread::spawn(move || {
        for i in 0..4 {
            println!("  Producer: sending {}", i);
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    // Consumers (multiple threads sharing the receiver)
    let mut handles = vec![];
    for consumer_id in 0..2 {
        let rx = std::sync::Arc::clone(&rx);
        let handle = thread::spawn(move || {
            loop {
                let msg = rx.lock().unwrap().try_recv();
                match msg {
                    Ok(val) => println!("  Consumer {}: received {}", consumer_id, val),
                    Err(_) => {
                        if consumer_id == 0 {
                            println!("  Consumers: no more messages");
                        }
                        break;
                    }
                }
                thread::sleep(Duration::from_millis(200));
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!();
}

// ============================================================================
// Main
// ============================================================================

fn main() {
    basic_channel();
    multiple_producers();
    work_distribution();
    pipeline();
    sync_channel();
    non_blocking_receive();
    bidirectional();
    fan_out();
}

// CHALLENGE EXERCISES:
//
// 1. Implement a rate limiter that sends at most N messages per second:
//    struct RateLimiter {
//        tx: mpsc::Sender<i32>,
//        // ...
//    }
//
// 2. Create a message router that dispatches messages to different
//    channels based on a routing key:
//    fn route_message(msg: Message, routers: Vec<mpsc::Sender<Message>>)
//
// 3. Implement a timeout wrapper:
//    fn recv_timeout<T>(rx: &mpsc::Receiver<T>, timeout: Duration) -> Result<T, TimeoutError>
//
// 4. Build a simple actor-style system where each thread is an "actor"
//    with a mailbox (channel) for receiving messages and a response channel
//
// 5. Implement work stealing: workers pull work from a shared queue
//    when they run out of work, instead of pushing work to them
