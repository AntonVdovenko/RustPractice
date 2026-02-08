// Exercise 3: Threads — Basic Multi-threaded Programming
//
// Learning Goals:
// 1. Create threads with std::thread::spawn
// 2. Move data into threads (move closures)
// 3. Use JoinHandle to collect results
// 4. Understand thread safety constraints
//
// Context for Python ML Engineers:
// Python's threading has the GIL (Global Interpreter Lock), which means
// only one thread runs at a time. Rust has true parallelism, but requires
// you to think about data sharing (which Python's GIL handles for you).

use std::thread;
use std::time::Duration;

// ============================================================================
// Part 1: Basic Thread Spawning
// ============================================================================

fn basic_thread_example() {
    println!("=== Part 1: Basic Thread Spawning ===\n");

    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("  Thread 1: count = {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });

    for i in 1..3 {
        println!("Main: count = {}", i);
        thread::sleep(Duration::from_millis(150));
    }

    println!("Main: waiting for thread to finish...");
    handle.join().unwrap();  // Block until thread finishes
    println!("Main: thread finished!\n");
}

// ============================================================================
// Part 2: Moving Data into Threads
// ============================================================================

fn move_data_into_thread() {
    println!("=== Part 2: Moving Data into Threads ===\n");

    let x = 5;
    let y = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        // move keyword: closure takes ownership of x and y
        println!("  Thread: x = {}, y = {:?}", x, y);
        x + y[0]  // Can use x and y in thread
    });

    // x and y are no longer accessible here (moved into thread)
    // println!("{}", x);  // ❌ Compile error!

    let result = handle.join().unwrap();
    println!("Main: thread returned {}\n", result);
}

// ============================================================================
// Part 3: Using JoinHandle to Collect Results
// ============================================================================

fn join_handle_results() {
    println!("=== Part 3: JoinHandle Results ===\n");

    let mut handles = vec![];

    for thread_id in 1..=3 {
        let handle = thread::spawn(move || {
            let mut sum = 0;
            for i in 1..=5 {
                sum += i;
                thread::sleep(Duration::from_millis(50));
            }
            println!("  Thread {}: sum = {}", thread_id, sum);
            (thread_id, sum)
        });
        handles.push(handle);
    }

    // Collect all results
    let mut total = 0;
    for handle in handles {
        let (thread_id, sum) = handle.join().unwrap();
        total += sum;
        println!("Main: received result from thread {}: {}", thread_id, sum);
    }

    println!("Main: total = {}\n", total);
}

// ============================================================================
// Part 4: Parallel Map (Computing Values in Parallel)
// ============================================================================
// This demonstrates a real use case: parallelizing computation like in ML

fn expensive_computation(x: i32) -> i32 {
    // Simulate expensive work (like a model prediction)
    thread::sleep(Duration::from_millis(100));
    x * x
}

fn parallel_map() {
    println!("=== Part 4: Parallel Map (ML Use Case) ===\n");

    let data = vec![1, 2, 3, 4, 5];
    let mut handles = vec![];

    // Spawn a thread for each item
    for value in data {
        let handle = thread::spawn(move || {
            let result = expensive_computation(value);
            (value, result)
        });
        handles.push(handle);
    }

    // Collect results (in the order threads complete, not input order)
    let mut results = vec![];
    for handle in handles {
        let (input, output) = handle.join().unwrap();
        results.push((input, output));
        println!("  {0}^2 = {1}", input, output);
    }

    println!("\nResults: {:?}\n", results);
}

// ============================================================================
// Part 5: Worker Threads (Thread Pool Pattern)
// ============================================================================
// Spawning one thread per task is wasteful. A thread pool reuses threads.

struct WorkerPool {
    workers: Vec<thread::JoinHandle<()>>,
}

impl WorkerPool {
    fn new(num_workers: usize) -> Self {
        let mut workers = Vec::with_capacity(num_workers);

        for id in 0..num_workers {
            let worker = thread::spawn(move || {
                println!("  Worker {} started", id);
                // In a real thread pool, this would wait for tasks
                // For now, we just print and exit
            });
            workers.push(worker);
        }

        WorkerPool { workers }
    }

    fn join_all(self) {
        for worker in self.workers {
            worker.join().unwrap();
        }
    }
}

fn thread_pool_example() {
    println!("=== Part 5: Thread Pool (Reusing Threads) ===\n");

    let pool = WorkerPool::new(4);
    pool.join_all();

    println!("All workers finished!\n");
}

// ============================================================================
// Part 6: Processing Data in Parallel Chunks
// ============================================================================
// Like a common ML pattern: process data batches in parallel

fn process_chunk(chunk: Vec<i32>, chunk_id: usize) -> (usize, i32) {
    // Simulate processing (e.g., computing features, inference)
    thread::sleep(Duration::from_millis(50));
    let sum: i32 = chunk.iter().sum();
    println!("  Processed chunk {}: sum = {}", chunk_id, sum);
    (chunk_id, sum)
}

fn parallel_chunk_processing() {
    println!("=== Part 6: Parallel Chunk Processing ===\n");

    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let chunk_size = 3;
    let mut handles = vec![];

    // Split data into chunks and process in parallel
    for (chunk_id, chunk) in data.chunks(chunk_size).enumerate() {
        let chunk = chunk.to_vec();
        let handle = thread::spawn(move || process_chunk(chunk, chunk_id));
        handles.push(handle);
    }

    // Collect results
    let mut all_sums = vec![];
    for handle in handles {
        let (_id, sum) = handle.join().unwrap();
        all_sums.push(sum);
    }

    println!("Total sum: {}\n", all_sums.iter().sum::<i32>());
}

// ============================================================================
// Part 7: Thread Naming and IDs
// ============================================================================

fn thread_naming() {
    println!("=== Part 7: Thread Naming and IDs ===\n");

    let builder = thread::Builder::new()
        .name("worker-1".to_string())
        .stack_size(1024 * 1024);

    let handle = builder.spawn(|| {
        println!("  Current thread: {:?}", thread::current().id());
        println!("  Thread name: {:?}", thread::current().name());
    }).unwrap();

    println!("Main thread: {:?}", thread::current().id());
    handle.join().unwrap();
    println!();
}

// ============================================================================
// Part 8: Scoped Threads (Borrowing into Threads)
// ============================================================================
// thread::scope allows threads to borrow from outer scope (no move needed!)

fn scoped_threads() {
    println!("=== Part 8: Scoped Threads (Rust 1.63+) ===\n");

    let data = vec![1, 2, 3, 4, 5];
    let mut results = vec![0; data.len()];

    // Threads created in a scope can borrow from the outer scope!
    thread::scope(|s| {
        for (i, &value) in data.iter().enumerate() {
            s.spawn(move || {
                // Can borrow data and results from outer scope
                let computed = value * 2;
                results[i] = computed;
                println!("  Thread computed: {} * 2 = {}", value, computed);
            });
        }
        // All threads finish before exiting the scope
    });

    println!("Results: {:?}\n", results);
}

// ============================================================================
// Main
// ============================================================================

fn main() {
    basic_thread_example();
    move_data_into_thread();
    join_handle_results();
    parallel_map();
    thread_pool_example();
    parallel_chunk_processing();
    thread_naming();
    scoped_threads();
}

// CHALLENGE EXERCISES:
//
// 1. Create a `sum_parallel` function that sums a Vec<i32> by splitting
//    into chunks and processing in parallel:
//    fn sum_parallel(data: Vec<i32>, num_threads: usize) -> i32
//
// 2. Implement a simple thread pool that accepts closures to execute:
//    struct TaskPool {
//        // ... internal state ...
//    }
//    impl TaskPool {
//        fn new(num_workers: usize) -> Self { ... }
//        fn execute<F>(&self, task: F) where F: FnOnce() + Send + 'static { ... }
//    }
//    (Hint: You'll need channels to pass work to worker threads)
//
// 3. Write a function that times how long work takes:
//    fn time_execution<F>(f: F) -> (F::Output, Duration)
//    where F: FnOnce() -> Output
//
// 4. Create threads that process a stream of numbers and stop when
//    they receive a stop signal (using channels, which we'll cover next)
//
// 5. Benchmark the difference between:
//    - Sequential processing
//    - Parallel processing with many threads
//    - Parallel processing with a thread pool
//    Vary the data size and number of threads to see tradeoffs.
