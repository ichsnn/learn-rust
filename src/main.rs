// Common Programming Language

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
    println!("Space length: {}, type is {}", spaces, std::any::type_name_of_val(&spaces));

    // let mut spaces = "    ";
    // spaces  = spaces.len(); // will compile-time error because different type
}
