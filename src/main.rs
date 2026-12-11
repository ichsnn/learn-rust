// Understanding ownership
// Ownership is Rust’s most unique feature and has deep implications for the rest of the language. It enables Rust to make memory safety guarantees without needing a garbage collector, so it’s important to understand how ownership works. In this chapter, we’ll talk about ownership as well as several related features: borrowing, slices, and how Rust lays data out in memory.

fn main() {
    // s is not valid here, since it's not yet declared
    let s = "hello"; // s is valid from this point forward

    // do stuff with s
    println!("{s}");

    let s = String::from("hello");
    println!("{s}");

    let mut s = String::from("hello");

    s.push_str(", world!"); // push_start() appends a literal to a string
    println!("{s}");

    // let s1 = String::from("hello");
    // let s2 = s1;
    // println!("{s1}"); // s1 move to s2, will error on s1 because borrow of moved value s1, ownership dari s1 pindah ke s2

    // Scope and Assignment
    let mut s = String::from("Hello"); // Hello ini akan di bebaskan memory kalau diubah kayak dibawah, dan bukan ditimpa tapi membuat heap baru yang berisi ahoy
    s = String::from("ahoy");

    println!("{s}, world!");

    // Variable and Data interacting with clone
    let s1 = String::from("halo");
    let s2 = s1.clone(); // with this function the heap will copied not replaced pointer
    println!("s1 = {s1}, s2 = {s2}");

    // Stack-Only Data: Copy
    let x = 5;
    let y = x; //  We don’t have a call to clone, but x is still valid and wasn’t moved into y. but need same data type, this x and y have same data type i32 by default
    println!("x = {x}, y = {y}");

    // The reason is that types such as integers that have a known size at compile time are stored entirely on the stack, so copies of the actual values are quick to make. That means there’s no reason we would want to prevent x from being valid after we create the variable y. In other words, there’s no difference between deep and shallow copying here, so calling clone wouldn’t do anything different from the usual shallow copying, and we can leave it out.

    // Ownership and Functions
    let s = String::from("hello"); // s come into scope
    takes_ownership(s); // s's value moves into the the function
    //  ... and so is no longer valid here
    // println!("{s}"); // not valid

    let x = 5; // x come into scope
    makes_copy(x); // x does NOT move into the function,
    // so it's okay to use x afterwards
    println!("{x}"); // valid

    // Return Values and Scope
    let s1 = gives_ownership(); // gives_ownership moves its return value into s1
    let s2 = String::from("hello"); // s2 comes into scopes
    println!("{s2}");
    let s3 = takes_and_gives_back(s2); //s2 is moved into takes_and_give_back, which also moves its return value into s3

    println!("{s1}");
    // println!("{s2}"); // the value has moved
    println!("{s3}");

    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);
    println!("{s2}");
    println!("{len}");
} // this scope is now over, and is no longer valid
// s3 goes out of scope and is dropped, s2 was moved, so nothing happens, s1 goes out of scope and is dropped

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

fn gives_ownership() -> String { // gives_ownership will move its return value into the function that calls it
    let some_string = String::from("yours"); // some_string come into scope
    return some_string; // some_string is returned and moves out to the calling function
}

fn takes_and_gives_back(a_string: String) -> String { // this function takes a String and returns a String. a_string comes into scope
    return a_string; // a_string is returned and moves out to be calling function
}

fn calculate_length(s: String) -> (String, usize) {
  let length = s.len();
  // return (s, s.len()); // s cannot use double because has borrowed
  return (s, length);
}