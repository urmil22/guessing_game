use std::io;
use rand::Rng;
use colored::*;

fn main() {
    println!("{}", "🎯 Guess the number between 1 and 100!".cyan());

    // range syntax: inclusive range (1..=100)
    let secret_number = rand::thread_rng().gen_range(1, 101);

    loop {
        println!("\nPlease enter your guess:");

        // Input as a mutable String
        let mut guess = String::new();

        // Read user input
        if let Err(e) = io::stdin().read_line(&mut guess) {
            eprintln!("{} {}", "❌ Failed to read input:".red(), e);
            continue;
        }

        // Try converting input to number
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{}", "⚠️  Please enter a valid number!".yellow());
                continue;
            }
        };

        println!("You guessed: {}", guess.to_string().blue());

        // Compare guess and give feedback
        match guess.cmp(&secret_number) {
            std::cmp::Ordering::Less => println!("{}", "Too small!".red()),
            std::cmp::Ordering::Greater => println!("{}", "Too big!".red()),
            std::cmp::Ordering::Equal => {
                println!("{}", "🎉 You win!".green());
                break;
            }
        }
    }
}
