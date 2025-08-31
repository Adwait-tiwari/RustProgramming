// fn anotherFunction() {
//     println!("It is a Another Function");
// }

// fn main() {
//     println!("Hello I am Adwait Tiwari");
//     anotherFunction();
// }

// program to find the even and odd number

use std::io;

fn check_number(num: i32) {
    if num % 2 == 0 {
        println!("Even Number");
    } else {
        println!("Odd Number");
    }
}

fn main() {
    let mut num = String::new();

    println!("Enter a number:");
    io::stdin()
        .read_line(&mut num)
        .expect("Failed to read line");

    // Convert String to i32
    let number: i32 = num.trim().parse().expect("Please enter a valid number");

    check_number(number);
}

// Return Function

// fn plusOne(x: i32) -> i32 {
//     x + 1
// }

// fn main() {
//     let x = plusOne(5);
//     println!("The Number which is Returned is {}", x);
// }
