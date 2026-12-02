use std::io;

use rand::RngExt;

fn main() {
    println!("Hello, world!");

    println!("Guess the number!");

    
    let secret_number = rand::rng().random_range(0..=100);
    println!("The secret number is: {}", secret_number);

    println!("Please input your guess.");
    
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
