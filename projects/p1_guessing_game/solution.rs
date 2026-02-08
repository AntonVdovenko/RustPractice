use std::io;
use std::cmp::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

// Simple Linear Congruential Generator (LCG)
struct RandomGenerator {
    current: u64,
}

impl RandomGenerator {
    fn new() -> Self {
        // Get system time as seed
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        RandomGenerator { current: seed }
    }

    fn next(&mut self) -> u32 {
        // LCG parameters (MINSTD)
        const A: u64 = 1103515245;
        const C: u64 = 12345;
        const M: u64 = 2147483647; // 2^31 - 1

        self.current = (A.wrapping_mul(self.current).wrapping_add(C)) % M;

        // Scale to 1-100
        ((self.current % 100) + 1) as u32
    }
}

fn main() {
    println!("Guess the number!");

    let mut rng = RandomGenerator::new();
    let secret_number = rng.next();

    let mut guess_count = 0;

    loop {
        println!("\nPlease input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a number!");
                continue;
            }
        };

        guess_count += 1;

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too large!"),
            Ordering::Equal => {
                println!("You win! You guessed correctly in {} tries!", guess_count);
                break;
            }
        }
    }
}
