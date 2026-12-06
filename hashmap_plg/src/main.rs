
use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, i32> = HashMap::new();

    // Insert some values into our HashMap
    scores.insert("Alice".to_string(), 10);
    scores.insert("Bob".to_string(), 20);

    println!("Initial map: {:?}", scores);

    // ------------------------------------------------
    // 1. get() - READ a value
    // ------------------------------------------------

    // get() returns Option<&i32>
    // Some(&10) means the key exists
    // None means the key doesn't exist

    let result = scores.get("Alice");

    println!("get Alice: {:?}", result);
    // Output: Some(10)

    let missing = scores.get("Charlie");

    println!("get Charlie: {:?}", missing);
    // Output: None

    // ------------------------------------------------
    // 2. Option - match Some and None
    // ------------------------------------------------

    // We don't know whether get() found a value.
    // match forces us to handle both possibilities.

    match scores.get("Alice") {
        Some(value) => println!("Alice has {} points", value),
        None => println!("Alice was not found"),
    }

    match scores.get("Charlie") {
        Some(value) => println!("Charlie has {} points", value),
        None => println!("Charlie was not found"),
    }

    // ------------------------------------------------
    // 3. unwrap() - extract the value from Some
    // ------------------------------------------------

    let value = scores.get("Alice").unwrap();

    println!("Unwrapped Alice: {}", value);
    // Output: 10

    // WARNING:
    // scores.get("Charlie").unwrap() would panic
    // because it returns None.

    // ------------------------------------------------
    // 4. get_mut() - MUTABLY borrow an existing value
    // ------------------------------------------------

    // Returns Option<&mut i32>
    // Some(&mut value) if found
    // None if missing

    if let Some(value) = scores.get_mut("Alice") {
        *value += 5;
    }

    println!("After Alice update: {:?}", scores);
    // Alice is now 15

    // ------------------------------------------------
    // 5. entry() and or_insert()
    // ------------------------------------------------

    // If Charlie exists, access his value.
    // If he doesn't, insert 0.
    // Returns a mutable reference to the value.

    let count = scores.entry("Charlie".to_string()).or_insert(0);

    // count is &mut i32
    // *count accesses the integer behind the reference
    *count += 1;

    println!("After Charlie entry: {:?}", scores);
    // Charlie is now 1

    // ------------------------------------------------
    // 6. Try entry() again
    // ------------------------------------------------

    // Charlie already exists.
    // or_insert(0) will NOT overwrite his current value.
    // It returns a mutable reference to the existing value.

    let count = scores.entry("Charlie".to_string()).or_insert(0);
    *count += 1;

    println!("Charlie incremented: {:?}", scores);
    // Charlie is now 2

    // ------------------------------------------------
    // 7. Your own experiment
    // ------------------------------------------------

    // Uncomment these lines and experiment:

    // let result = scores.get_mut("Bob");
    // println!("{:?}", result);

    // let result = scores.get_mut("Unknown");
    // println!("{:?}", result);

    // let result = scores.get("Unknown").unwrap();
    // println!("{:?}", result);
    // What happens here? Why?
}
