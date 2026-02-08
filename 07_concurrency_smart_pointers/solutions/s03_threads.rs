// Solution 3: Threads — Complete Working Examples

use std::thread;
use std::time::Duration;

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
    handle.join().unwrap();
    println!("Main: thread finished!\n");
}

fn move_data_into_thread() {
    println!("=== Part 2: Moving Data into Threads ===\n");

    let x = 5;
    let y = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("  Thread: x = {}, y = {:?}", x, y);
        x + y[0]
    });

    let result = handle.join().unwrap();
    println!("Main: thread returned {}\n", result);
}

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

    let mut total = 0;
    for handle in handles {
        let (thread_id, sum) = handle.join().unwrap();
        total += sum;
        println!("Main: received result from thread {}: {}", thread_id, sum);
    }

    println!("Main: total = {}\n", total);
}

fn expensive_computation(x: i32) -> i32 {
    thread::sleep(Duration::from_millis(100));
    x * x
}

fn parallel_map() {
    println!("=== Part 4: Parallel Map (ML Use Case) ===\n");

    let data = vec![1, 2, 3, 4, 5];
    let mut handles = vec![];

    for value in data {
        let handle = thread::spawn(move || {
            let result = expensive_computation(value);
            (value, result)
        });
        handles.push(handle);
    }

    let mut results = vec![];
    for handle in handles {
        let (input, output) = handle.join().unwrap();
        results.push((input, output));
        println!("  {0}^2 = {1}", input, output);
    }

    println!("\nResults: {:?}\n", results);
}

struct WorkerPool {
    workers: Vec<thread::JoinHandle<()>>,
}

impl WorkerPool {
    fn new(num_workers: usize) -> Self {
        let mut workers = Vec::with_capacity(num_workers);

        for id in 0..num_workers {
            let worker = thread::spawn(move || {
                println!("  Worker {} started", id);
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

fn process_chunk(chunk: Vec<i32>, chunk_id: usize) -> (usize, i32) {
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

    for (chunk_id, chunk) in data.chunks(chunk_size).enumerate() {
        let chunk = chunk.to_vec();
        let handle = thread::spawn(move || process_chunk(chunk, chunk_id));
        handles.push(handle);
    }

    let mut all_sums = vec![];
    for handle in handles {
        let (_id, sum) = handle.join().unwrap();
        all_sums.push(sum);
    }

    println!("Total sum: {}\n", all_sums.iter().sum::<i32>());
}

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

fn scoped_threads() {
    println!("=== Part 8: Scoped Threads (Rust 1.63+) ===\n");

    let data = vec![1, 2, 3, 4, 5];
    let mut results = vec![0; data.len()];

    thread::scope(|s| {
        for (i, &value) in data.iter().enumerate() {
            s.spawn(move || {
                let computed = value * 2;
                results[i] = computed;
                println!("  Thread computed: {} * 2 = {}", value, computed);
            });
        }
    });

    println!("Results: {:?}\n", results);
}

// Challenge 1: sum_parallel
fn sum_parallel(data: Vec<i32>, num_threads: usize) -> i32 {
    let chunk_size = (data.len() + num_threads - 1) / num_threads;
    let mut handles = vec![];

    for chunk in data.chunks(chunk_size) {
        let chunk = chunk.to_vec();
        let handle = thread::spawn(move || {
            chunk.iter().sum::<i32>()
        });
        handles.push(handle);
    }

    let mut total = 0;
    for handle in handles {
        total += handle.join().unwrap();
    }
    total
}

// Challenge 3: time_execution
use std::time::Instant;

fn time_execution<F, O>(f: F) -> (O, Duration)
where
    F: FnOnce() -> O,
{
    let start = Instant::now();
    let output = f();
    let elapsed = start.elapsed();
    (output, elapsed)
}

fn main() {
    basic_thread_example();
    move_data_into_thread();
    join_handle_results();
    parallel_map();
    thread_pool_example();
    parallel_chunk_processing();
    thread_naming();
    scoped_threads();

    println!("=== Challenge 1: sum_parallel ===\n");
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let sum = sum_parallel(data, 4);
    println!("Parallel sum (4 threads): {}\n", sum);

    println!("=== Challenge 3: time_execution ===\n");
    let (result, duration) = time_execution(|| {
        let mut sum = 0;
        for i in 1..=100 {
            sum += i;
        }
        sum
    });
    println!("Result: {}", result);
    println!("Time: {:?}\n", duration);
}
