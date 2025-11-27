use std::io;
use rand::Rng;
use std::cmp::Ordering;

mod spells;

fn main() {
    println!("🧙‍♂Welcome, apprentice wizard!");
    println!("Your Rust journey begins here.");
    // spells::summon_fire();
    // spells::summon_water();
    println!("Your quest: divine the number through incantations!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("🔮 Cast your divination spell (enter a number):");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Your spell fizzled...");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("That was no number, just arcane gibberish!");
                continue;
            }
        };
        println!("✨ You conjured: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too weak... the number is greater!"),
            Ordering::Greater => println!("Too strong... the number is lesser!"),
            Ordering::Equal => {
                println!("🎉 By the stars, you've divined the secret number!");
                spells::victory();
                break;
            }
        }
    }
}
