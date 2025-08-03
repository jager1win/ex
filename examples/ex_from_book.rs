use rand::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    chris12();

    if 0 < 1 {
        fib();
        c2far();
        gthen();
        ife();
    }
}

fn chris12() {
    let days: [&str; 12] = [
        "first", "second", "third", "forth", "fifth", "sixth", "seventh", "eight", "ninth",
        "tenth", "eleventh", "twelfth",
    ];
    let string2: &str = "My true love sent to me";
    let gifts: [&str; 12] = [
        "Twelve drummers drumming",
        "Eleven pipers piping",
        "Ten lords a-leaping",
        "Nine ladies dancing",
        "Eight maids a-milking",
        "Seven swans a-swimming",
        "Six geese a-laying",
        "Five gold rings",
        "Four calling birds",
        "Three french hens",
        "Two turtle doves and",
        "A partridge in a pear tree.",
    ];

    for (d, item) in days.iter().enumerate() {
        println!("On the {item} day of Christmas");
        println!("{string2}");
        let f = gifts.len() - 1 - d;
        let g_slice: &[&str] = &gifts[f..12];
        for g in g_slice {
            println!("{g}")
        }

        println!()
    }
}

fn fib() {
    println!("Показать число Фибоначчи по порядковому номеру. Первое число равно 0");
    println!("Для выхода вместо числа введите букву");
    loop {
        println!("Укажите порядковый номер числа из последовательности Фибоначчи:");
        let mut fibn = String::new();

        io::stdin()
            .read_line(&mut fibn)
            .expect("Failed to read line");

        let fibn: u128 = match fibn.trim().parse() {
            Ok(num) => num,
            Err(_) => break,
        };

        let fib_number: u128 = fib_calc(fibn);

        println!("F{fibn} = {fib_number}");
    }

    fn fib_calc(n: u128) -> u128 {
        let mut a = 0;
        let mut b = 1;
        for _p in 0..n {
            println!("{_p} - {a}");
            let temp = a;
            a = b;
            b += temp;
        }
        a
    }
}

fn c2far() {
    println!("Программа конвертации Цельсия в Фаренгейты");
    println!("Для выхода вместо числа введите букву");
    loop {
        println!("Укажите температуру по Цельсию:");
        let mut cels = String::new();

        io::stdin()
            .read_line(&mut cels)
            .expect("Failed to read line");

        let celsn: u32 = match cels.trim().parse() {
            Ok(num) => num,
            Err(_) => break,
        };

        let farn = celsn * 9 / 5 + 32;

        println!("{celsn} °C = {farn} °F");
    }
}

fn ife() {
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}

fn gthen() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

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
    }
}
