use std::io;

fn main(){
    println!("Show the Fibonacci number by ordinal number. The first number is 0");
    println!("To exit, enter a letter instead of a number");
    loop {
        println!("Specify the ordinal number of the number from the Fibonacci sequence:");
        println!("x <= 185");
        let mut fibn = String::new();

        io::stdin()
            .read_line(&mut fibn)
            .expect("Failed to read line");

        let fibn: u128 = match fibn.trim().parse() {
            Ok(num) if num <= 185 => num,
            _ => break,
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
