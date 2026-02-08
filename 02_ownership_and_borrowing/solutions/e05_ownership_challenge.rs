// SOLUTION: Exercise 05 - Ownership Challenge
//
// Complete implementation demonstrating all ownership concepts together.

// CHALLENGE 1: User Profile Struct (COMPLETE)

struct User {
    name: String,
    email: String,
    age: u32,
}

impl User {
    // Takes ownership of name and email
    fn new(name: String, email: String, age: u32) -> User {
        User { name, email, age }
    }

    // Borrows self immutably
    fn display(&self) {
        println!("Name: {}, Email: {}, Age: {}", self.name, self.email, self.age);
    }

    // Borrows self mutably
    fn update_email(&mut self, new_email: String) {
        self.email = new_email;
    }

    // Takes ownership of self (consumes it)
    // Returns a new User with uppercase name
    fn into_uppercase_name(self) -> User {
        User {
            name: self.name.to_uppercase(),
            email: self.email,
            age: self.age,
        }
    }
}

// EXPLANATION:
// - new() takes ownership: it's responsible for creating the User
// - display() takes &self: just reading, no modification needed
// - update_email() takes &mut self: needs to modify the email
// - into_uppercase_name() takes self: consumes the User to create a new one
//   (Note the "into_" prefix convention for functions that consume)
//
// This demonstrates:
// - Ownership transfer (new, into_uppercase_name)
// - Immutable borrowing (&self in display)
// - Mutable borrowing (&mut self in update_email)
// - Methods that return modified versions of self

// CHALLENGE 2: Document Collection (COMPLETE)

struct DocumentCollection {
    title: String,
    documents: Vec<String>,
}

impl DocumentCollection {
    // Create new collection, takes ownership of title
    fn new(title: String) -> Self {
        DocumentCollection {
            title,
            documents: Vec::new(),
        }
    }

    // Add a document (takes ownership of the document string)
    fn add_document(&mut self, doc: String) {
        self.documents.push(doc);
    }

    // Get a document as a slice (borrows and returns borrow)
    fn get_document(&self, index: usize) -> Option<&str> {
        self.documents.get(index).map(|s| s.as_str())
    }

    // Count documents (just reads, borrows immutably)
    fn documents_count(&self) -> usize {
        self.documents.len()
    }

    // Consume self and return documents vector
    fn into_vec(self) -> Vec<String> {
        self.documents
    }
}

// EXPLANATION:
// - new(): takes ownership of title, creates empty vector
// - add_document(): takes ownership of document, stores it in vector
// - get_document(): borrows self, returns Option<&str> (borrowed reference)
//   Uses Option to handle index out of bounds safely
// - documents_count(): borrows self immutably, just counts
// - into_vec(): takes ownership of self (consumes it), returns documents
//   After calling this, the collection is no longer valid
//
// This demonstrates:
// - Struct ownership patterns
// - Taking ownership of fields
// - Returning borrowed references (&str from &String)
// - Consuming self with into_vec

// CHALLENGE 3: String Processor (COMPLETE)

fn process_string(s: &str) -> String {
    // Takes a &str (borrows), returns owned String
    s.trim()          // Remove whitespace (returns &str)
        .to_uppercase()  // Convert to uppercase (returns String)
}

// EXPLANATION:
// - Takes &str: flexible, doesn't require ownership
// - Returns String: the result is newly allocated, we own it
// - Pattern: "input as reference, output as owned value"
// - This is common: functions that process data and return new results
//
// Why does this work?
// - s.trim() returns &str (borrowed from s)
// - .to_uppercase() consumes the &str and returns new String (allocated)
// - We return ownership of that new String to the caller

// CHALLENGE 4: Mixing Ownership Patterns (COMPLETE)

fn join_strings(strings: Vec<String>) -> String {
    // Takes ownership of vec, returns owned String
    strings.join(", ")
}

// EXPLANATION:
// - Takes ownership of Vec<String>: we own all the strings
// - Returns String: a newly allocated joined result
// - After calling: the original vec is consumed (no longer valid)
// - This is useful when you need to combine owned values

fn to_str_vec(strings: &[String]) -> Vec<&str> {
    // Borrows slice of strings, returns vec of borrowed references
    strings.iter().map(|s| s.as_str()).collect()
}

// EXPLANATION:
// - Takes &[String]: borrows the slice, doesn't own strings
// - Returns Vec<&str>: a new vec of references to original strings
// - After calling: original strings still owned by caller
// - This is efficient: no allocations, just borrowing
//
// Comparison:
// - join_strings: takes ownership, consumes, can't reuse input
// - to_str_vec: borrows, non-destructive, input still valid

// CHALLENGE 5: Data Pipeline (COMPLETE)

struct DataItem {
    id: u32,
    value: String,
    timestamp: u64,
}

impl DataItem {
    fn new(id: u32, value: String, timestamp: u64) -> Self {
        DataItem {
            id,
            value,
            timestamp,
        }
    }

    // Borrows self immutably
    fn summary(&self) -> String {
        format!("ID: {}, Value: {}", self.id, self.value)
    }
}

fn process_items(items: Vec<DataItem>) -> Vec<String> {
    // Takes ownership of vec of DataItems
    // Returns owned vec of Strings with processed results
    items.into_iter().map(|item| item.summary()).collect()
}

// EXPLANATION:
// - Takes ownership of Vec<DataItem>: consumes the items
// - into_iter(): consumes the vec, iterates over owned items
// - item.summary(): borrows item immutably to create summary
// - collect(): gathers results into new Vec<String>
// - Returns owned Vec<String>
// - After calling: original items are consumed
//
// This demonstrates:
// - Using into_iter() to consume collections
// - Calling methods on items (which borrow them temporarily)
// - Building new collections from results

fn extract_data(items: &[DataItem]) -> Vec<&str> {
    // Borrows slice of DataItems
    // Returns vec of borrowed references to values
    items.iter().map(|item| item.value.as_str()).collect()
}

// EXPLANATION:
// - Takes &[DataItem]: borrows, doesn't own
// - iter(): borrows items immutably for iteration
// - item.value.as_str(): borrows value, returns &str
// - Returns Vec<&str>: a vec of borrowed references
// - After calling: original items still owned and valid
// - This is non-destructive data extraction
//
// Comparison:
// - process_items: consumes items, transforms them
// - extract_data: borrows items, extracts references
// - Choose based on whether you need to consume or just extract

// COMPLETE TEST FUNCTIONS

fn challenge_1() {
    println!("=== Challenge 1: User Profile ===");

    // Create user (new() takes ownership of strings)
    let mut user = User::new(
        String::from("Alice"),
        String::from("alice@example.com"),
        30,
    );

    // Display (display() borrows self immutably)
    user.display();

    // Update email (update_email() borrows self mutably)
    user.update_email(String::from("newemail@example.com"));
    user.display();

    // Convert to uppercase (into_uppercase_name() takes ownership)
    let user_upper = user.into_uppercase_name();
    user_upper.display();

    // user is no longer valid - into_uppercase_name consumed it
    // println!("{:?}", user);  // This would error

    println!();
}

fn challenge_2() {
    println!("=== Challenge 2: Document Collection ===");

    let mut collection = DocumentCollection::new(String::from("My Project"));

    // Add documents (add_document takes ownership of each)
    collection.add_document(String::from("Document 1"));
    collection.add_document(String::from("Document 2"));

    // Count (documents_count borrows immutably)
    println!("Count: {}", collection.documents_count());

    // Get document (get_document borrows immutably, returns &str)
    if let Some(doc) = collection.get_document(0) {
        println!("First document: {}", doc);
    }

    // Take ownership of documents (into_vec consumes collection)
    let docs = collection.into_vec();
    println!("Documents: {:?}", docs);

    // collection is no longer valid - into_vec consumed it

    println!();
}

fn challenge_3() {
    println!("=== Challenge 3: String Processor ===");

    let input = "  hello world  ";
    let result = process_string(input);  // process_string borrows input
    println!("Processed: '{}'", result);

    // input is still valid! (borrowed, not moved)
    println!("Original: '{}'", input);

    println!();
}

fn challenge_4() {
    println!("=== Challenge 4: Mixing Ownership ===");

    // First example: join_strings takes ownership
    let strings = vec![
        String::from("hello"),
        String::from("world"),
        String::from("rust"),
    ];

    let joined = join_strings(strings);  // Takes ownership
    println!("Joined: {}", joined);

    // strings is no longer valid - join_strings consumed it
    // println!("strings: {:?}", strings);  // ERROR

    println!();

    // Second example: to_str_vec borrows
    let strings = vec![
        String::from("apple"),
        String::from("banana"),
        String::from("cherry"),
    ];

    let strs = to_str_vec(&strings);  // Borrows
    println!("As &str: {:?}", strs);

    // strings is STILL valid! (borrowed, not moved)
    println!("Original: {:?}", strings);

    println!();
}

fn challenge_5() {
    println!("=== Challenge 5: Data Pipeline ===");

    // Create some items
    let items = vec![
        DataItem::new(1, String::from("temp: 25C"), 1000),
        DataItem::new(2, String::from("temp: 26C"), 2000),
        DataItem::new(3, String::from("temp: 24C"), 3000),
    ];

    // First pipeline: process items (consumes)
    let items_copy = vec![
        DataItem::new(1, String::from("temp: 25C"), 1000),
        DataItem::new(2, String::from("temp: 26C"), 2000),
        DataItem::new(3, String::from("temp: 24C"), 3000),
    ];

    let summaries = process_items(items_copy);
    println!("Processed: {:?}", summaries);

    // items_copy is no longer valid

    println!();

    // Second pipeline: extract data (borrows)
    let values = extract_data(&items);
    println!("Extracted: {:?}", values);

    // items is STILL valid! (borrowed, not moved)
    println!("Original items count: {}", items.len());

    println!();
}

fn main() {
    println!("Ownership Challenge Solutions");
    println!("==============================\n");

    challenge_1();
    challenge_2();
    challenge_3();
    challenge_4();
    challenge_5();

    println!("=== KEY LEARNINGS ===");
    println!();
    println!("1. OWNERSHIP PATTERNS:");
    println!("   - Functions can TAKE ownership (consume values)");
    println!("   - Functions can BORROW (use temporarily, return unchanged)");
    println!("   - Functions can MUTATE (borrow mutably, return modified)");
    println!();
    println!("2. BORROWING IN METHODS:");
    println!("   - &self: read-only access, multiple borrows OK");
    println!("   - &mut self: read-write access, only one mutable borrow");
    println!("   - self: takes ownership, consumes the object");
    println!();
    println!("3. DESIGNING FUNCTIONS:");
    println!("   - Borrow when: you just need to read/use data");
    println!("   - Take ownership when: you need to own the data");
    println!("   - Return ownership when: the result is new data");
    println!();
    println!("4. EFFICIENCY:");
    println!("   - Borrowing: zero cost, no allocation needed");
    println!("   - Ownership transfer: fast, no deep copy");
    println!("   - Clone: expensive, use only when necessary");
    println!();
    println!("5. SAFETY:");
    println!("   - Compiler prevents dangling references");
    println!("   - Compiler prevents use-after-free");
    println!("   - Compiler prevents data races");
    println!("   - All checked at COMPILE TIME, not runtime!");
}
