fn main() {
    let mut myNum: i32 = 12;
    let mut myDoubleNum: f64 = 5.44;
    let mut myChar: char = 'D';

    println!("My Number is {}", myNum);
    println!("My Number is {}", myDoubleNum);
    println!("My Number is {}", myChar);

    let myBoolean: bool = true;

    println!("The Answer is {}", myBoolean);

    let myText: &str = "adwait";

    println!("The string is {}", myText);

    let mut tup: (i32, char, bool, &str) = (12, 'D', true, "AdwaitTiwari");

    println!("The tuple is {:?}", tup);

    let mut arr: [i32; 3] = [1, 2, 3];

    println!("The Array is {:?}", arr);

    myNum = 32;
    println!("My Number is {}", myNum);

    tup = (45, 'A', false, "Ronaldo");
    println!("The tuple is {:?}", tup);

    arr = [24, 57, 100];
    println!("The Array is {:?}", arr);
    //User Defined Variable
}
