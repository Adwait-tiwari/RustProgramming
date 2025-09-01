// fn main() {
//     let mut counter = 0;

//     let result = loop {
//         counter += 1;
//         println!("The Result is {}", counter);
//         if counter == 10 {
//             break counter * 2;
//         }
//     };

//     assert_eq!(result, 20);
//     println!("The Result is {}", counter);
// }

#![allow(unreachable_code, unused_labels)]

fn main() {
    'outer: loop {
        println!("Entered the outer loop");

        'inner: loop {
            println!("Entered the inner loop");

            // This would break only the inner loop
            //break;

            // This breaks the outer loop
            break 'outer;
        }

        println!("This point will never be reached");
    }

    println!("Exited the outer loop");
}
