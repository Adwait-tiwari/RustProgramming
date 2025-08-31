fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;
        println!("The result is {}", counter);

        if counter == 10 {
            break;
        }
    };
}
