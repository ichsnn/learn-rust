use std::{cmp::Ordering, io};

use rand::RngExt;

fn main() {
    println!("Hello, world!");

    println!("Guess the number!");

    let secret_number = rand::rng().random_range(0..=100);

    println!("Please input your guess.");

    let mut your_guessed = String::new();

    loop {
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Input not valid, should be a number");
                continue;
            }
        };

        println!("You guessed: {guess}");

        your_guessed = your_guessed + &guess.to_string() + " ";

        match guess.cmp(&secret_number) {
            Ordering::Less => {
                println!("------------------------");
                println!("Too small");
                println!("Your last guessed: {your_guessed}")
            },
            Ordering::Greater => {
                println!("------------------------");
                println!("Too big");
                println!("Your last guessed: {your_guessed}")
            },
            Ordering::Equal => {
                println!("------------------------");
                println!("You win!");
                break;
            }
        }
    }
}
