// fn main() {
//     let mut counter = 0;

//     let result = loop {
//         counter += 1;
//         println!("The result is {}", counter);

//         if counter == 10 {
//             break;
//         }
//     };
// }

// fn main() {
//     let mut count = 0u32;

//     println!("Let's count until infinity!");

//     // Infinite loop
//     loop {
//         count += 1;

//         if count == 3 {
//             println!("three");

//             // Skip the rest of this iteration
//             continue;
//         }

//         println!("{}", count);

//         if count == 5 {
//             println!("OK, that's enough");

//             // Exit this loop
//             break;
//         }
//     }
// }

fn main() {
    // `n` will take the values: 1, 2, ..., 100 in each iteration
    for n in 1..50 {
        if n % 15 == 0 {
            println!("fizzbuzz");
        } else if n % 3 == 0 {
            println!("fizz");
        } else if n % 5 == 0 {
            println!("buzz");
        } else {
            println!("{}", n);
        }
    }
}
