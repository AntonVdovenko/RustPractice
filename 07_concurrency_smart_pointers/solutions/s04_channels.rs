// Solution 4: Channels — Complete Working Examples

use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

fn basic_channel() {
    println!("=== Part 1: Basic Channel ===\n");

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let messages = vec!["hello", "from", "the", "thread"];

        for msg in messages {
            println!("  Sending: {}", msg);
            tx.send(msg).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    while let Ok(msg) = rx.recv() {
        println!("Main received: {}", msg);
    }
    println!();
}

fn multiple_producers() {
    println!("=== Part 2: Multiple Producers ===\n");

    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone();
    thread::spawn(move || {
        for i in 0..3 {
            let msg = format!("Producer 1 message {}", i);
            tx1.send(msg).unwrap();
            thread::sleep(Duration::from_millis(150));
        }
    });

    let tx2 = tx.clone();
    thread::spawn(move || {
        for i in 0..3 {
            let msg = format!("Producer 2 message {}", i);
            tx2.send(msg).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    drop(tx);

    println!("Consumer receiving messages:");
    for msg in rx {
        println!("  Received: {}", msg);
    }
    println!();
}

struct WorkItem {
    id: usize,
    data: Vec<i32>,
}

fn process_work_item(item: WorkItem) -> (usize, i32) {
    let sum: i32 = item.data.iter().sum();
    thread::sleep(Duration::from_millis(100));
    (item.id, sum)
}

fn work_distribution() {
    println!("=== Part 3: Work Distribution ===\n");

    let (tx, rx) = mpsc::channel();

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

    println!("Processing work items:");
    for item in rx {
        let (id, result) = process_work_item(item);
        println!("  Processed item {}: sum = {}", id, result);
    }
    println!();
}

fn pipeline() {
    println!("=== Part 4: Pipeline ===\n");

    let (tx1, rx1) = mpsc::channel();
    let (tx2, rx2) = mpsc::channel();

    thread::spawn(move || {
        for i in 1..=5 {
            println!("  Stage 1: generating {}", i);
            tx1.send(i).unwrap();
            thread::sleep(Duration::from_millis(50));
        }
    });

    thread::spawn(move || {
        for val in rx1 {
            let squared = val * val;
            println!("  Stage 2: {} -> {}", val, squared);
            tx2.send(squared).unwrap();
            thread::sleep(Duration::from_millis(75));
        }
    });

    println!("Stage 3 consuming:");
    for val in rx2 {
        println!("  Received: {}", val);
    }
    println!();
}

fn sync_channel() {
    println!("=== Part 5: Synchronous (Buffered) Channel ===\n");

    let (tx, rx) = mpsc::sync_channel(2);

    thread::spawn(move || {
        for i in 0..5 {
            println!("  Sending message {}", i);
            tx.send(i).unwrap();
            println!("    Message {} sent", i);
        }
    });

    thread::sleep(Duration::from_secs(1));

    println!("Main receiving:");
    while let Ok(val) = rx.recv() {
        println!("  Received: {}", val);
        thread::sleep(Duration::from_millis(100));
    }
    println!();
}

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

fn bidirectional() {
    println!("=== Part 7: Bidirectional Communication ===\n");

    let (tx_main, rx_main) = mpsc::channel();
    let (tx_thread, rx_thread) = mpsc::channel();

    thread::spawn(move || {
        if let Ok(msg) = rx_main.recv() {
            println!("  Thread received: {}", msg);
            let response = format!("Response to: {}", msg);
            tx_thread.send(response).unwrap();
        }
    });

    println!("Main sending: Hello Thread");
    tx_main.send("Hello Thread".to_string()).unwrap();

    if let Ok(response) = rx_thread.recv() {
        println!("Main received: {}", response);
    }
    println!();
}

fn fan_out() {
    println!("=== Part 8: Fan-out Pattern ===\n");

    let (tx, rx) = mpsc::channel();
    let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));

    thread::spawn(move || {
        for i in 0..4 {
            println!("  Producer: sending {}", i);
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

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

// Challenge 1: RateLimiter
use std::time::Instant;

struct RateLimiter {
    tx: mpsc::Sender<i32>,
    messages_per_sec: usize,
    last_send: std::sync::Arc<std::sync::Mutex<Instant>>,
}

impl RateLimiter {
    fn new(tx: mpsc::Sender<i32>, messages_per_sec: usize) -> Self {
        RateLimiter {
            tx,
            messages_per_sec,
            last_send: std::sync::Arc::new(std::sync::Mutex::new(Instant::now())),
        }
    }

    fn send(&self, msg: i32) -> Result<(), mpsc::SendError<i32>> {
        let now = Instant::now();
        let mut last = self.last_send.lock().unwrap();
        let interval = Duration::from_millis(1000 / self.messages_per_sec as u64);

        if now.duration_since(*last) >= interval {
            *last = now;
            self.tx.send(msg)?;
        }
        Ok(())
    }
}

fn main() {
    basic_channel();
    multiple_producers();
    work_distribution();
    pipeline();
    sync_channel();
    non_blocking_receive();
    bidirectional();
    fan_out();

    println!("=== Challenge 1: RateLimiter ===\n");
    let (tx, rx) = mpsc::channel();
    let limiter = RateLimiter::new(tx, 3);

    thread::spawn(move || {
        for i in 0..10 {
            let _ = limiter.send(i);
            println!("  Attempted to send: {}", i);
        }
    });

    println!("Receiving (max 3/sec):");
    while let Ok(val) = rx.recv() {
        println!("  Received: {}", val);
    }
}
