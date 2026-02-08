use std::io;
use std::cmp::Ordering;

// TODO: Implement a simple Linear Congruential Generator (LCG)
// Function signature: fn simple_random(seed: u64) -> u32
// Requirements:
// - Take a seed parameter
// - Use parameters: a=1103515245, c=12345, m=(2^31) - 1
// - Return a random number between 1 and 100
// - Hint: You'll need to keep track of state, consider using a static mut or returning both next value and seed
struct RandomGenerator {
    // TODO: Add fields to track the current state of the LCG
}

impl RandomGenerator {
    fn new() -> Self {
        // TODO: Initialize the generator with a seed (you can use system time or a fixed value)
        todo!()
    }

    fn next(&mut self) -> u32 {
        // TODO: Generate next random number using LCG formula
        // Return a u32 between 1 and 100
        todo!()
    }
}

fn main() {
    println!("Guess the number!");

    // TODO: Create a random generator and get the secret number
    let mut rng = RandomGenerator::new();
    let secret_number = rng.next();

    // TODO: Track the number of guesses
    let mut guess_count = 0;

    // TODO: Loop until the player guesses correctly
    loop {
        println!("\nPlease input your guess.");

        // TODO: Create a mutable String to hold user input
        let mut guess = String::new();

        // TODO: Read a line from stdin into the guess variable
        // Handle errors with .expect()
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // TODO: Parse the input into a u32
        // Handle invalid input (non-numeric) by printing an error and continuing the loop
        let guess: u32 = match guess.trim().parse() {
            // TODO: On success (Ok), return the parsed number
            // TODO: On error (Err), print "Please type a number!" and continue to next iteration
            todo!()
        };

        // TODO: Increment the guess counter

        println!("You guessed: {}", guess);

        // TODO: Compare the guess with the secret number using a match on Ordering
        match guess.cmp(&secret_number) {
            // TODO: If guess is Less than secret, print "Too small!"
            // TODO: If guess is Greater than secret, print "Too large!"
            // TODO: If guess is Equal to secret:
            //   - Print "You win!"
            //   - Print the guess count
            //   - Break out of the loop
            todo!()
        }
    }
}
