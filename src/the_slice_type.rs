// The Slice Type

fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s); // word will get the value 5
    println!("{word}"); // 5
    println!("{s}"); // hello world

    s.clear(); // this empties the String, making it equal to ""
    println!("{s}"); // s will empty

    let s = String::from("hello world");
    let hello = &s[0..5]; // borrow from s to get from index 0..5  [starting_index..ending_index], this only reference from s not copy the value
    let world = &s[6..11]; // borrow from s to get from index 6..11
    println!("{hello}");
    println!("{world}");

    let mut s = String::from("hello world");
    let word = get_first_word(&s);
    // s.clear(); // error
    println!("{word}");

    let my_string = String::from("hello word");

    let word = get_first_word(&my_string[0..6]); // get_first_word works on slices of 'String's, whether partial or whole
    println!("{word}");
    let word = get_first_word(&my_string[..]); // get_first_word also works on references to 'String's, which are equivalent to whole slice of 'String'
    println!("{word}");

    let my_literal_string = "hello world";
    
    let word = get_first_word(&my_literal_string[0..6]); // get_first_word works on slices of string literals, whether partial or whole
    let word = get_first_word(&my_literal_string[..]);

    // Because the string literal *are* string slices already this work too, whiteout the slice syntax
    let word = get_first_word(&my_literal_string);
    
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    assert_eq!(slice, &[2, 3]);
}

fn first_word(s: &String) -> usize {
    let byte = s.as_bytes();
    for (i, &item) in byte.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    s.len()
}

// fn get_first_word(s: &String) -> &str {
//     let bytes = s.as_bytes();
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return &s[0..i];
//         }
//     }

//     &s[..]
// }

// s: &str parameter can allow &String and &str
fn get_first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
