// References & Borrowing

fn main() {
    let s1 = String::from("hello");
    let len = s1.len();
    let calculated_length = calculate_length(&s1);

    println!("The length of '{s1}' is {len}");
    println!("{calculated_length}");

    let mut s = String::from("hello");

    change(&mut s);
    println!("{s1}"); // but not changed the reference

    let mut s2 = String::from("hello");

    let r1 = &mut s2;
    // let r2 = &mut s2; // cannot borrow s2 as mutable than once at a time
    println!("{r1} r2");

    let mut s3 = String::from("hello");
    {
        let r1 = &mut s3;
        println!("{r1}");
    } // r1 goes out scope here, so we can make a reference with no problem
    let r2 = &mut s3;
    println!("{r2}");

    let mut s4 = String::from("hello");
    let r1 = &s4; // no problem
    let r2 = &s4; // no problem

    // let r3 = &mut s4; // BIG PROBLEM
    println!("{r1}");
    println!("{r2}");
    // println!("{r3}");

    // Dangling Reference
    let reference_to_nothing = dangle();
    println!("{}", reference_to_nothing);
}

fn calculate_length(s: &String) -> usize {
    // s is a reference to a String
    s.len()
} // Here, s goes out of scope. But because s does not have ownership of what it refers to, the string is not dropped

fn change(some_string: &mut String) {
    some_string.push_str(", world!"); // its borrowed
    println!("from change function: {some_string}");
}

fn dangle() -> String {
    let s = String::from("hello");
    s
}
