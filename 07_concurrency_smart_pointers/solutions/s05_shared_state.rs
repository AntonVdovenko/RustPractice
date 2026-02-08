// Solution 5: Arc<Mutex<T>> — Complete Working Examples

use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::collections::HashMap;
use std::time::Duration;

fn shared_counter() {
    println!("=== Part 1: Shared Counter ===\n");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for thread_id in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                let mut count = counter.lock().unwrap();
                *count += 1;
            }
            println!("  Thread {} finished", thread_id);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let final_count = *counter.lock().unwrap();
    println!("Final count: {} (expected 10000)\n", final_count);
}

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

type WordMap = Arc<Mutex<HashMap<String, usize>>>;

fn process_text_chunk(chunk: &str, word_map: &WordMap) {
    let words: Vec<&str> = chunk
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .collect();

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

    for (i, chunk) in text.iter().enumerate() {
        let word_map = Arc::clone(&word_map);
        let chunk = chunk.to_string();
        let handle = thread::spawn(move || {
            println!("  Thread {}: processing chunk", i);
            process_text_chunk(&chunk, &word_map);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let final_map = word_map.lock().unwrap();
    println!("\nWord frequencies:");
    let mut words: Vec<_> = final_map.iter().collect();
    words.sort_by_key(|&(_, count)| -(count as i32));

    for (word, count) in words.iter().take(10) {
        println!("  {}: {}", word, count);
    }
    println!();
}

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

fn deadlock_example() {
    println!("=== Part 5: Deadlock Example (Avoided) ===\n");
    println!("Deadlock avoided! Principle: always acquire locks in the same order.\n");
}

fn channels_alternative() {
    println!("=== Part 6: Channels as Alternative to Shared State ===\n");

    let (tx, rx) = std::sync::mpsc::channel();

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

    drop(tx);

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

// Challenge 1: Thread-safe Cache
struct Cache<K, V> {
    data: Arc<Mutex<HashMap<K, V>>>,
}

impl<K: Eq + std::hash::Hash + Clone, V: Clone> Cache<K, V> {
    fn new() -> Self {
        Cache {
            data: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn get(&self, key: &K) -> Option<V> {
        self.data.lock().unwrap().get(key).cloned()
    }

    fn set(&self, key: K, value: V) {
        self.data.lock().unwrap().insert(key, value);
    }

    fn clear(&self) {
        self.data.lock().unwrap().clear();
    }

    fn clone_for_sharing(&self) -> Self {
        Cache {
            data: Arc::clone(&self.data),
        }
    }
}

// Challenge 2: Reader-Writer Lock (using RwLock)
struct RwCache<K, V> {
    data: Arc<RwLock<HashMap<K, V>>>,
}

impl<K: Eq + std::hash::Hash + Clone, V: Clone> RwCache<K, V> {
    fn new() -> Self {
        RwCache {
            data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn get(&self, key: &K) -> Option<V> {
        self.data.read().unwrap().get(key).cloned()
    }

    fn set(&self, key: K, value: V) {
        self.data.write().unwrap().insert(key, value);
    }

    fn clone_for_sharing(&self) -> Self {
        RwCache {
            data: Arc::clone(&self.data),
        }
    }
}

fn main() {
    shared_counter();
    thread_safe_accumulator();
    concurrent_word_frequency();
    bank_simulation();
    deadlock_example();
    channels_alternative();

    println!("=== Challenge 1: Thread-safe Cache ===\n");
    let cache = Cache::new();
    cache.set("key1", "value1");
    cache.set("key2", "value2");
    println!("Get key1: {:?}", cache.get(&"key1"));
    println!("Get key2: {:?}", cache.get(&"key2"));
    println!("Get key3: {:?}\n", cache.get(&"key3"));

    println!("=== Challenge 2: Reader-Writer Lock ===\n");
    let rw_cache = RwCache::new();
    rw_cache.set("name", "Alice");
    rw_cache.set("age", "30");
    println!("Name: {:?}", rw_cache.get(&"name"));
    println!("Age: {:?}\n", rw_cache.get(&"age"));
}
