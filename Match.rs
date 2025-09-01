// fn main() {
//     let number = 11;

//     println!("Tell me about : {}", number);
//     match number {
//         1 => println!("One!"),

//         2 | 3 | 5 | 7 | 11 => println!("This is a prime"),

//         13..=19 => println!("A teen"),

//         _ => println!("Ain't special"),
//     }

//     let boolean = true;
//     // Match is an expression too
//     let binary = match boolean {
//         // The arms of a match must cover all the possible values
//         false => 0,
//         true => 1,
//         // TODO ^ Try commenting out one of these arms
//     };

//     println!("{} -> {}", boolean, binary);
// }

fn main() {
    let triple = (0, -2, 3);

    println!("Tell me about {:?}", triple);

    match triple {
        (0, y, z) => println!("First is `0`, `y` is {:?}, and `z` is {:?}", y, z),
        (1, ..) => println!("First is `1` and the rest doesn't matter"),
        (.., 2) => println!("last is `2` and the rest doesn't matter"),
        (3, .., 4) => println!("First is `3`, last is `4`, and the rest doesn't matter"),

        _ => println!("It doesn't matter what they are"),
    }
}
