// Fahrenheit Celsius Converter

use std::io::{self, Write};

fn main() {
    'temperature_converter_loop: loop {
        clear_screen();
        let mut type_of_converter = String::new();
        println!();
        println!("Please select a type of converter");
        println!("[1] Celsius to Fahrenheit");
        println!("[2] Fahrenheit to Celsius");
        println!("[0] Close");
        print!("Input your type (0/1/2): ");
        io::stdout().flush().unwrap();

        io::stdin()
            .read_line(&mut type_of_converter)
            .expect("Failed to read line");

        let input_type: u8 = match type_of_converter.trim().parse() {
            Ok(num @ 0..=2) => num,
            _ => {
                println!("Not valid type");
                continue 'temperature_converter_loop;
            }
        };

        if input_type == 0 {
            break 'temperature_converter_loop;
        }

        'converter_loop: loop {
            println!("---------------------------------------------------------------------");
            match input_type {
                1 => println!("Celsius to Fahrenheit Converter"),
                2 => println!("Fahrenheit to Celsius Converter"),
                _ => unreachable!(),
            }
            println!("Input \"back\" to go to previous menu");

            let mut input = String::new();

            print!("Please input the number: ");
            io::stdout().flush().unwrap();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            if input.trim() == "back" {
                break 'converter_loop;
            }

            let number: f32 = match input.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Not valid input!");
                    continue;
                }
            };

            if input_type == 1 {
                // convert to Celsius
                let result = celsius_to_fahrenheit(number);
                println!("{number}C = {result}F");
            } else {
                // convert to fahrenheit
                let result = fahrenheit_to_celsius(number);
                println!("{number}F = {result}C");
            }
        }
    }
}

fn clear_screen() {
    print!("\x1B[2J\x1B[H");
    io::stdout().flush().unwrap();
}

fn celsius_to_fahrenheit(celsius: f32) -> f32 {
    return (celsius * 1.8) + 32.0;
}

fn fahrenheit_to_celsius(fahrenheit: f32) -> f32 {
    return (fahrenheit - 32.0) / 1.8;
}
