// fibonacci number

use std::io::{self, Write};

fn main() {
    loop {
        print!("Input the n of fibonacci: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let n: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Not a number");
                continue;
            },
        };

        println!("F{} = {}", n, fibonacci_generator(n))
    }
}

fn fibonacci_generator(n: u32) -> u128 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_generator(n - 1) + fibonacci_generator(n - 2),
    }
}
