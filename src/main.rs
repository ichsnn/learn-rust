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
} // this scope is now over, and is no longer valid

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}
