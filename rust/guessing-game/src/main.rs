use std::io;
fn main() {
    let secret: u32 = rand::random_range(1..=100);

    let mut input = String::new();
    let mut guess: u32;
    loop {
        input.clear();
        println!("Enter a number:: ");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        guess = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                input.clear();
                println!("Given input is not a number!");
                continue;
            }
        };

        if guess == secret {
            println!("Yay! you guessed it right.");
            break;
        } else if guess < secret {
            println!("Too less. Try again!")
        } else {
            println!("Too high. Try again!")
        }
    }

    println!("Secret is {}", secret);
    println!("You guessed: {}", guess);
}
