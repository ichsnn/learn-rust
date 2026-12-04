// Common Programming Language

use std::fmt::Display;

fn main() {
    // Variable and Mutability

    let x = 5;
    println!("The value of x: {x}");
    let x = 6; // can recreate variable with same name
    // x = 7; cannot assign twice to immutable variable
    println!("The value of x: {x}");

    // Mutable Variable
    let mut x = 7;
    println!("The value of x: {x}");
    x = 10; // can overwrite the value of x, if x is mutable variable
    println!("The value of x: {x}");
    // ---------------------------------------------------------------------------

    // Declaring Constants
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    // THREE_HOURS_IN_SECONDS = 70; cannot assign to this expression
    println!("Three hours in seconds: {THREE_HOURS_IN_SECONDS}");
    // ---------------------------------------------------------------------------

    //Shadowing
    let x = 5;
    let x = x + 1; // if we do this we can sum value from previous variable
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}"); // 12
    }
    println!("The value of x is: {x}"); // 6
    // Shadowing is different from marking a variable as mut because we’ll get a compile-time error if we accidentally try to reassign to this variable without using the let keyword. By using let, we can perform a few transformations on a value but have the variable be immutable after those transformations have completed.
    // The other difference between mut and shadowing is that because we’re effectively creating a new variable when we use the let keyword again, we can change the type of the value but reuse the same name. For example, say our program asks a user to show how many spaces they want between some text by inputting space characters, and then we want to store that input as a number:
    let spaces = "    "; // has a string type
    println!("Spaces type is {}", std::any::type_name_of_val(spaces));
    let spaces = spaces.len(); // has number type
    println!(
        "Space length: {}, type is {}",
        spaces,
        std::any::type_name_of_val(&spaces)
    );

    // let mut spaces = "    ";
    // spaces  = spaces.len(); // will compile-time error because different type

    // ---------------------------------------------------------------------------

    // Data Types
    let guess: u32 = "42".parse().expect("Not a number!"); // we should add "u32" annotation shown in the preceding code. If we don't add u32, Rust will display the error which mean compiler needs more information to know which type we want to use.
    println!(
        "Guess is {}, the type is {}",
        guess,
        std::any::type_name_of_val(&guess)
    );

    // Floating Point Types
    let x = 2.0; // f64
    println!(
        "The value of x is {}, the type is {}",
        x,
        std::any::type_name_of_val(&x)
    );
    let y: f32 = 3.0; // f32
    println!(
        "The value of y is {}, the type is {}",
        y,
        std::any::type_name_of_val(&y)
    );

    // Numeric Operations
    // addition
    let sum = 5 + 10;
    println!("{sum}");

    // subtraction
    let difference = 95.5 - 4.3;
    println!("{difference}");

    // multiplication
    let product = 4 * 30;
    println!("{product}");

    // division
    let quotient = 56.7 / 32.2;
    println!("{quotient}");
    let truncated = -5 / 3;
    println!("{truncated}");

    // remainder
    let remainder = 43 % 5;
    println!("{remainder}");

    // The Boolean Type
    let t = true;
    println!("The value of t is {t}");
    let f: bool = false;
    println!("The value of f is {f}");

    // The Character Type
    let c = 'z';
    println!("{c}");
    let z: char = 'Z';
    println!("{z}");
    let emote_batu = '🗿';
    println!("{emote_batu}");

    // Compound Types

    // The tuple type
    // A tuple is a general way of grouping together a number of values with a variety of types into one compound type. Tuples have a fixed length: Once declared, they cannot grow or shrink in size.
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!(
        "The value of x is {}, The value of y is {}, and The value of z is {}",
        x, y, z
    );

    let x: (i32, f64, u8) = (500, 6.4, 1);
    let five_hundred = x.0;
    let six_point_four = x.1;
    let one = x.2;
    println!(
        "five hunder {}, six point four {}, one {}",
        five_hundred, six_point_four, one
    );

    // The array type
    // Another way to have a collection of multiple values is with an array. Unlike a tuple, every element of an array must have the same type. Unlike arrays in some other languages, arrays in Rust have a fixed length.
    let a = [1, 2, 3, 4, 5];
    let months = [
        "January",
        "February",
        "March",
        "April",
        "Mei",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

    fn print_array_value<T: Display>(items: &[T]) {
        for (index, value) in items.iter().enumerate() {
            println!("Index {index} = {value}")
        }
    }

    print_array_value(&a);

    print_array_value(&months);

    let b: [i32; 3] = [1, 2, 3];
    print_array_value(&b);

    // Different between tuple and array is tuple can store different data types while the array is only store same data types

    let a = [3; 5]; // The array named a will contain 5 elements that will all be set to the value 3 initially. This is the same as writing let a = [3, 3, 3, 3, 3]; but in a more concise way.
    print_array_value(&a);

    // Array Element Access
    // An array is a single chunk of memory of a known, fixed size that can be allocated on the stack. You can access elements of an array using indexing, like this:
    let a = [1, 2, 3, 4, 5];
    let first = a[0];
    let last = a[4];
    print_array_value(&a);
    println!("First is {first}");
    println!("Last is {last}");
    // --------------------------------------------------------

    // Functions
    another_function();

    // Parameters
    another_function_2(10);

    print_labeled_measurement(30, 'k');

    // Statements and Expressions
    let x = {
        let y = 3;
        y + 1 // retun value of y+1 for x variable, dont add semicolon ";" to return
    };
    println!("The value of x is {x}");

    // Functions with return values
    let x = five();
    println!("The value of x is {x}");
    println!("Five is {}", five());

    let x_plus_one = plus_one(10);
    println!("X plus one is {x_plus_one}");
    // -------------------------------------------------------------

    // Control Flow

    // if expressions
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    if number != 0 {
        println!("number is not zero");
    } else {
        println!("number is zero");
    }

    if number % 2 == 1 {
        println!("number is odd");
    } else {
        println!("number is even");
    }

    // Using if in let Statement
    let a = if number % 2 == 1 { "odd" } else { "even" }; // only work for same type
    println!("a is {a}");

    // Repetition with loop

    // Returning values from loops
    let mut counter = 0;
    let result = loop {
        counter += 1;
        println!("again! {counter}");
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The result is {result}");

    // Disambiguating with Loop Labels
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("End count = {count}");

    // Streamlining Conditional Loop with while
    let mut number = 3;
    while number != 0 {
        println!("{number}");

        number -= 1;
    }
    println!("LIFTOFF!!!");

    // Looping Through a Collection with for
    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);
        index += 1;
    }

    for number in (1..4).rev() {
        println!("{number}");
    }

    println!("LIFTOFF!!!");
}

// Functions
fn another_function() {
    println!("Another functions.");
}

fn another_function_2(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
