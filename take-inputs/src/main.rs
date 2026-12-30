use std::io;

fn main() {
    let mut name_input = String::new();
    println!("Enter your name: ");
    io::stdin().read_line(&mut name_input).expect("Failed read line");
    let mut age_input = String::new();
    println!("Enter your age: ");
    io::stdin().read_line(&mut age_input).expect("Failed read line");

    let name = name_input.trim();
    let age : i64 = age_input.trim().parse().expect("Please type a number");

    println!("Name: {}",name);
    println!("Age: {}",age);
}
