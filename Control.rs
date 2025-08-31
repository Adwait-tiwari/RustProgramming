use std::io::{self, Write};

fn solve(num: i32) -> &'static str {
    // if num % 2 == 0 {
    //     "Number is Even"
    // } else {
    //     "Number is Odd"
    // }

    if num % 4 == 0 {
        "number is divisible by 4"
    } else if num % 3 == 0 {
        "number is divisible by 3"
    } else if num % 2 == 0 {
        "number is divisible by 2"
    } else {
        "number is not divisible by 4, 3, or 2"
    }
}

fn main() {
    let mut num = String::new();

    print!("Enter the Number  : ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut num)
        .expect("Failed to read Line");

    let number: i32 = num.trim().parse().expect("Enter the Valid Number");

    let result = solve(number);

    println!("The Result of the number : {}", result);
}
