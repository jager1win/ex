//use rand::Rng;
//use std::cmp::Ordering;
//use std::io;
const CCC: char = '😻';
fn main() {
    let x = 5;
    println!("The value of x is: {x}");
    let x = x + 1;
    let tup = (500, 6.4, 1);
    let tup1 = tup.1;
    let a = [1,2,3,4,5];
    let a1 = a[4];

    {
        let x = "x * 2";
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
    println!("The value of CCC is: {CCC}");
    println!("The value of tup is: {tup1}");
    println!("The value of a is: {a1}");
    /*println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    //println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }*/
}
