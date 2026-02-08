// Exercise 5: Arc<Mutex<T>> — Thread-safe Shared Mutable State
//
// Learning Goals:
// 1. Use Mutex<T> to protect shared data
// 2. Use Arc<T> to share ownership across threads
// 3. Combine them as Arc<Mutex<T>> for thread-safe shared state
// 4. Build concurrent applications (counters, word frequency processing)
// 5. Understand deadlock risks
//
// Context for Python ML Engineers:
// This is equivalent to Python objects shared across threads.
// In Python, the GIL makes this safe but slow.
// In Rust, you get safety + speed, but must explicitly use Mutex and Arc.

use std::sync::{Arc, Mutex};
use std::thread;
use std::collections::HashMap;
use std::time::Duration;

// ============================================================================
// Part 1: Simple Shared Counter
// ============================================================================

fn shared_counter() {
    println!("=== Part 1: Shared Counter ===\n");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    // 10 threads, each incrementing counter 1000 times
    for thread_id in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                // Acquire lock, increment, release lock
                let mut count = counter.lock().unwrap();
                *count += 1;
            }
            println!("  Thread {} finished", thread_id);
        });
        handles.push(handle);
    }

    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }

    let final_count = *counter.lock().unwrap();
    println!("Final count: {} (expected 10000)\n", final_count);
}

// ============================================================================
// Part 2: Thread-safe Accumulator
// ============================================================================

struct Accumulator {
    sum: Arc<Mutex<i32>>,
    count: Arc<Mutex<usize>>,
}

impl Accumulator {
    fn new() -> Self {
        Accumulator {
            sum: Arc::new(Mutex::new(0)),
            count: Arc::new(Mutex::new(0)),
        }
    }

    fn add(&self, value: i32) {
        *self.sum.lock().unwrap() += value;
        *self.count.lock().unwrap() += 1;
    }

    fn get_average(&self) -> f64 {
        let sum = *self.sum.lock().unwrap();
        let count = *self.count.lock().unwrap();
        if count == 0 {
            0.0
        } else {
            sum as f64 / count as f64
        }
    }

    // Clone for sharing
    fn clone_for_sharing(&self) -> Self {
        Accumulator {
            sum: Arc::clone(&self.sum),
            count: Arc::clone(&self.count),
        }
    }
}

fn thread_safe_accumulator() {
    println!("=== Part 2: Thread-safe Accumulator ===\n");

    let acc = Accumulator::new();
    let mut handles = vec![];

    // Each thread adds different values
    for thread_id in 0..5 {
        let acc_clone = acc.clone_for_sharing();
        let handle = thread::spawn(move || {
            for i in 0..10 {
                let value = (thread_id * 10 + i) as i32;
                acc_clone.add(value);
                println!("  Thread {} added: {}", thread_id, value);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Average: {:.2}\n", acc.get_average());
}

// ============================================================================
// Part 3: Word Frequency Counter (ML-relevant: batch processing)
// ============================================================================
// Process text chunks in parallel and count word frequencies

type WordMap = Arc<Mutex<HashMap<String, usize>>>;

fn process_text_chunk(chunk: &str, word_map: &WordMap) {
    let words: Vec<&str> = chunk
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .collect();

    // Acquire lock once and process multiple updates
    let mut map = word_map.lock().unwrap();
    for word in words {
        let word_lower = word.to_lowercase();
        *map.entry(word_lower).or_insert(0) += 1;
    }
}

fn concurrent_word_frequency() {
    println!("=== Part 3: Concurrent Word Frequency Counter ===\n");

    let text = vec![
        "The quick brown fox jumps over the lazy dog. The fox is very quick.",
        "A fast brown fox and a quick red fox. The dogs are lazy.",
        "Quick brown foxes jump. Lazy dogs rest. Quick is good.",
        "The quick quick fox. The lazy lazy dog.",
    ];

    let word_map: WordMap = Arc::new(Mutex::new(HashMap::new()));
    let mut handles = vec![];

    // Process each text chunk in a separate thread
    for (i, chunk) in text.iter().enumerate() {
        let word_map = Arc::clone(&word_map);
        let chunk = chunk.to_string();
        let handle = thread::spawn(move || {
            println!("  Thread {}: processing chunk", i);
            process_text_chunk(&chunk, &word_map);
        });
        handles.push(handle);
    }

    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }

    // Print results
    let final_map = word_map.lock().unwrap();
    println!("\nWord frequencies:");
    let mut words: Vec<_> = final_map.iter().collect();
    words.sort_by_key(|&(_, count)| -(count as i32));  // Sort by frequency

    for (word, count) in words.iter().take(10) {
        println!("  {}: {}", word, count);
    }
    println!();
}

// ============================================================================
// Part 4: Bank Account Simulation (Transfer Money Between Accounts)
// ============================================================================

struct BankAccount {
    id: usize,
    balance: Arc<Mutex<f64>>,
}

impl BankAccount {
    fn new(id: usize, initial_balance: f64) -> Self {
        BankAccount {
            id,
            balance: Arc::new(Mutex::new(initial_balance)),
        }
    }

    fn get_balance(&self) -> f64 {
        *self.balance.lock().unwrap()
    }

    fn deposit(&self, amount: f64) {
        let mut balance = self.balance.lock().unwrap();
        *balance += amount;
    }

    fn withdraw(&self, amount: f64) -> bool {
        let mut balance = self.balance.lock().unwrap();
        if *balance >= amount {
            *balance -= amount;
            true
        } else {
            false
        }
    }

    fn transfer(&self, to: &BankAccount, amount: f64) -> bool {
        if self.withdraw(amount) {
            to.deposit(amount);
            true
        } else {
            false
        }
    }

    fn clone_for_sharing(&self) -> BankAccount {
        BankAccount {
            id: self.id,
            balance: Arc::clone(&self.balance),
        }
    }
}

fn bank_simulation() {
    println!("=== Part 4: Bank Account Transfers ===\n");

    let account1 = BankAccount::new(1, 1000.0);
    let account2 = BankAccount::new(2, 500.0);

    println!("Initial:");
    println!("  Account 1: ${:.2}", account1.get_balance());
    println!("  Account 2: ${:.2}\n", account2.get_balance());

    let mut handles = vec![];

    // Thread 1: Account 1 transfers to Account 2
    {
        let acc1 = account1.clone_for_sharing();
        let acc2 = account2.clone_for_sharing();
        let handle = thread::spawn(move || {
            for i in 0..5 {
                let success = acc1.transfer(&acc2, 100.0);
                println!("  Transfer from 1 to 2 ({}): {}", i + 1, if success { "OK" } else { "FAILED" });
                thread::sleep(Duration::from_millis(50));
            }
        });
        handles.push(handle);
    }

    // Thread 2: Account 2 transfers to Account 1
    {
        let acc1 = account1.clone_for_sharing();
        let acc2 = account2.clone_for_sharing();
        let handle = thread::spawn(move || {
            for i in 0..3 {
                let success = acc2.transfer(&acc1, 50.0);
                println!("  Transfer from 2 to 1 ({}): {}", i + 1, if success { "OK" } else { "FAILED" });
                thread::sleep(Duration::from_millis(75));
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("\nFinal:");
    println!("  Account 1: ${:.2}", account1.get_balance());
    println!("  Account 2: ${:.2}", account2.get_balance());
    println!("  Total: ${:.2}\n", account1.get_balance() + account2.get_balance());
}

// ============================================================================
// Part 5: Deadlock Example (and how to avoid it)
// ============================================================================

fn deadlock_example() {
    println!("=== Part 5: Deadlock Example (Commented Out) ===\n");

    // WARNING: This code WILL DEADLOCK if uncommented!
    // Deadlock occurs when:
    // - Thread A holds lock1 and tries to acquire lock2
    // - Thread B holds lock2 and tries to acquire lock1
    // Both threads wait forever.

    /*
    let lock1 = Arc::new(Mutex::new(1));
    let lock2 = Arc::new(Mutex::new(2));

    let l1 = Arc::clone(&lock1);
    let l2 = Arc::clone(&lock2);

    let handle1 = thread::spawn(move || {
        let guard1 = l1.lock().unwrap();
        println!("Thread 1: acquired lock1");
        thread::sleep(Duration::from_millis(100));
        println!("Thread 1: trying to acquire lock2...");
        let guard2 = l2.lock().unwrap();  // DEADLOCK! Thread 2 has lock2
        println!("Thread 1: acquired lock2");
    });

    let l1 = Arc::clone(&lock1);
    let l2 = Arc::clone(&lock2);

    let handle2 = thread::spawn(move || {
        let guard2 = l2.lock().unwrap();
        println!("Thread 2: acquired lock2");
        thread::sleep(Duration::from_millis(50));
        println!("Thread 2: trying to acquire lock1...");
        let guard1 = l1.lock().unwrap();  // DEADLOCK! Thread 1 has lock1
        println!("Thread 2: acquired lock1");
    });

    handle1.join().unwrap();
    handle2.join().unwrap();
    */

    println!("Deadlock avoided! Principle: always acquire locks in the same order.\n");
}

// ============================================================================
// Part 6: Lock-free with Channels (Alternative to Shared State)
// ============================================================================

fn channels_alternative() {
    println!("=== Part 6: Channels as Alternative to Shared State ===\n");

    let (tx, rx) = std::sync::mpsc::channel();

    // Workers send their results
    for worker_id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for i in 0..3 {
                let result = worker_id * 10 + i;
                tx.send(result).unwrap();
                thread::sleep(Duration::from_millis(50));
            }
        });
    }

    // Drop original transmitter
    drop(tx);

    // Collector thread
    let handle = thread::spawn(|| {
        let mut total = 0;
        for result in rx {
            println!("  Received: {}", result);
            total += result;
        }
        total
    });

    let total = handle.join().unwrap();
    println!("Total: {} (vs shared state approach, this avoids locks entirely)\n", total);
}

// ============================================================================
// Main
// ============================================================================

fn main() {
    shared_counter();
    thread_safe_accumulator();
    concurrent_word_frequency();
    bank_simulation();
    deadlock_example();
    channels_alternative();
}

// CHALLENGE EXERCISES:
//
// 1. Implement a thread-safe cache:
//    struct Cache<K, V> {
//        data: Arc<Mutex<HashMap<K, V>>>,
//    }
//    Methods: get(key), set(key, value), clear()
//
// 2. Create a reader-writer lock (multiple readers, single writer):
//    Use std::sync::RwLock instead of Mutex
//
// 3. Implement a barrier synchronization:
//    All N threads wait until all have reached a point, then proceed together
//
// 4. Build a work queue:
//    - Main thread adds tasks
//    - Worker threads pull tasks and execute them
//    - All workers block when queue is empty, wake when tasks arrive
//
// 5. Modify concurrent_word_frequency to:
//    - Use a larger text corpus
//    - Benchmark with different numbers of threads
//    - Compare performance with sequential processing
//    - Try using channels instead of Arc<Mutex<HashMap>>
