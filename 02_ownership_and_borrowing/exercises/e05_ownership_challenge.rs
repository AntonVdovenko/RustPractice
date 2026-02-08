// Exercise 05: Ownership Challenge
//
// A comprehensive exercise combining all ownership concepts.
// You'll implement a simple data structure with methods that demonstrate:
// - Structs that own data
// - Methods that take ownership vs borrow
// - Proper use of &self, &mut self, and self
// - String ownership patterns

// CHALLENGE 1: User Profile Struct
// Create a struct representing a user profile.
// Requirements:
// - name: String (owned)
// - email: String (owned)
// - age: u32

// TODO: Define the User struct
// struct User {
//     // Add fields here
// }

// Implement methods on User:

// TODO: Implement 'new' method
// - Takes ownership of name and email (they're Strings)
// - Returns a User
// impl User {
//     fn new(name: String, email: String, age: u32) -> User {
//         // Return a new User
//     }
// }

// TODO: Implement 'display' method
// - Takes &self (borrows)
// - Prints user info
// fn display(&self) {
//     println!("Name: {}, Email: {}, Age: {}", self.name, self.email, self.age);
// }

// TODO: Implement 'update_email' method
// - Takes &mut self (mutable borrow)
// - Takes new_email: String (owned)
// - Updates the email field
// fn update_email(&mut self, new_email: String) {
//     // Update self.email
// }

// TODO: Implement 'into_uppercase_name' method
// - Takes self (takes ownership)
// - Returns a User with uppercase name
// - Original User is consumed
// fn into_uppercase_name(self) -> User {
//     // Create and return new User with uppercase name
// }

// CHALLENGE 2: Document Collection
// Create a struct that holds multiple documents.
// Requirements:
// - title: String (owned)
// - documents: Vec<String> (owned)

// TODO: Define the DocumentCollection struct

// TODO: Implement methods:
// - new(title: String) -> Self
// - add_document(&mut self, doc: String)
// - get_document(&self, index: usize) -> Option<&str>
// - documents_count(&self) -> usize
// - into_vec(self) -> Vec<String>  // Consumes self, returns documents

// CHALLENGE 3: String Processor
// Create a function that processes strings using borrowing efficiently.

// TODO: Implement this function
// - Takes a &str (borrows)
// - Returns a String (owned result)
// - Converts to uppercase, removes leading/trailing spaces
// fn process_string(s: &str) -> String {
//     // Implement processing
// }

// CHALLENGE 4: Mixing Ownership Patterns
// Demonstrate ownership in a realistic scenario.

// TODO: Implement this function
// - Takes a Vec<String> (owned)
// - Returns a single String (owned, concatenated with ", ")
// - Original vec is consumed
// fn join_strings(strings: Vec<String>) -> String {
//     // Join the strings
// }

// TODO: Implement this function
// - Takes a &[String] (borrowed slice)
// - Returns a Vec<&str> (vec of borrowed slices)
// - Original strings still owned by caller
// fn to_str_vec(strings: &[String]) -> Vec<&str> {
//     // Convert to str references
// }

// CHALLENGE 5: Data Pipeline
// Build a realistic data processing pipeline.

// TODO: Define a DataItem struct
// struct DataItem {
//     // Should own its data
// }

// TODO: Implement a function that:
// - Takes a Vec<DataItem> (owned)
// - Processes each item (reads with &self)
// - Returns a Vec<String> with results (owned)
// - Original vec is consumed
// fn process_items(items: Vec<DataItem>) -> Vec<String> {
//     // Process and return results
// }

// TODO: Implement a function that:
// - Takes a &[DataItem] (borrowed slice)
// - Returns a Vec<&str> (borrowed references to data)
// - Original items are NOT consumed
// fn extract_data(items: &[DataItem]) -> Vec<&str> {
//     // Extract references to data
// }

fn main() {
    println!("Ownership Challenge Exercises");
    println!("=================================");
    println!();
    println!("Challenge 1: User Profile");
    println!("CHALLENGE_1();");
    println!();
    println!("Challenge 2: Document Collection");
    println!("CHALLENGE_2();");
    println!();
    println!("Challenge 3: String Processor");
    println!("CHALLENGE_3();");
    println!();
    println!("Challenge 4: Mixing Ownership");
    println!("CHALLENGE_4();");
    println!();
    println!("Challenge 5: Data Pipeline");
    println!("CHALLENGE_5();");
    println!();
    println!("Instructions:");
    println!("1. Uncomment the struct and function definitions");
    println!("2. Implement each function/method");
    println!("3. Test each challenge function");
    println!("4. Pay attention to: ownership, borrowing, &self, &mut self, self");
}

// Example test functions (uncomment and implement):
//
// fn CHALLENGE_1() {
//     println!("Testing User Profile");
//
//     // Create user
//     let mut user = User::new(
//         String::from("Alice"),
//         String::from("alice@example.com"),
//         30,
//     );
//
//     // Display (borrows)
//     user.display();
//
//     // Update email (mutable borrow)
//     user.update_email(String::from("newemail@example.com"));
//     user.display();
//
//     // Convert to uppercase (takes ownership)
//     let user_upper = user.into_uppercase_name();
//     user_upper.display();
//
//     // user is no longer valid after into_uppercase_name
//     // println!("{:?}", user);  // This would error
// }
//
// fn CHALLENGE_2() {
//     println!("Testing Document Collection");
//
//     let mut collection = DocumentCollection::new(
//         String::from("My Project")
//     );
//
//     collection.add_document(String::from("Document 1"));
//     collection.add_document(String::from("Document 2"));
//
//     println!("Count: {}", collection.documents_count());
//
//     if let Some(doc) = collection.get_document(0) {
//         println!("First document: {}", doc);
//     }
//
//     // Take ownership of documents
//     let docs = collection.into_vec();
//     println!("Documents: {:?}", docs);
// }
//
// fn CHALLENGE_3() {
//     println!("Testing String Processor");
//
//     let input = "  hello world  ";
//     let result = process_string(input);
//     println!("Processed: {}", result);
//
//     // input is still valid (borrowed)
//     println!("Original: {}", input);
// }
//
// fn CHALLENGE_4() {
//     println!("Testing Ownership Mixing");
//
//     let strings = vec![
//         String::from("hello"),
//         String::from("world"),
//         String::from("rust"),
//     ];
//
//     let joined = join_strings(strings);
//     println!("Joined: {}", joined);
//     // strings no longer valid
//
//     let strings = vec![
//         String::from("apple"),
//         String::from("banana"),
//         String::from("cherry"),
//     ];
//
//     let strs = to_str_vec(&strings);
//     println!("As &str: {:?}", strs);
//     // strings still valid!
//     println!("Original: {:?}", strings);
// }
