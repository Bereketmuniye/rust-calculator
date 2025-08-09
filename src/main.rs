use std::io;

fn add(a: i64, b: i64) -> i64 {
    a + b
}
fn sub(a: i64, b: i64) -> i64 {
    a - b
}
fn multiply(a: i64, b: i64) -> i64 {
    a * b
}
fn divide(a: i64, b: i64) -> f64 {
    if b != 0 {
        a as f64 / b as f64
    } else {
        panic!("Division by zero is not allowed");
    }
}




fn main() {
    println!("Welcome to the Rust Calculator!");
    loop{
        println!("Please select an operation:");
        println!("1. Addition");
        println!("2. Subtraction");
        println!("3. Multiplication");
        println!("4. Division");
        println!("5. Exit");
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read line");
        let choice: i32 = choice.trim().parse().expect("Please enter a valid number");
        match choice {
            1 => {
                println!("You chose Addition.");
                println!("Enter a number:");
                let mut x = String::new();
                io::stdin().read_line(&mut x).expect("Failed to read line");
                let x: i64 = x.trim().parse().expect("Please enter a valid number");

                println!("Enter another number:");
                let mut y = String::new();
                io::stdin().read_line(&mut y).expect("Failed to read line");
                let y: i64 = y.trim().parse().expect("Please enter a valid number");
                println!("Result: {}", add(x, y));

            }
            2 => {
                println!("You chose Subtraction.");
                   println!("Enter a number:");
                let mut x = String::new();
                io::stdin().read_line(&mut x).expect("Failed to read line");
                let x: i64 = x.trim().parse().expect("Please enter a valid number");

                println!("Enter another number:");
                let mut y = String::new();
                io::stdin().read_line(&mut y).expect("Failed to read line");
                let y: i64 = y.trim().parse().expect("Please enter a valid number");
                println!("Result: {}", sub(x, y));

            }
            3 => {
                println!("You chose Multiplication.");
                   println!("Enter a number:");
                let mut x = String::new();
                io::stdin().read_line(&mut x).expect("Failed to read line");
                let x: i64 = x.trim().parse().expect("Please enter a valid number");
                println!("Enter another number:");
                let mut y = String::new();
                io::stdin().read_line(&mut y).expect("Failed to read line");
                let y: i64 = y.trim().parse().expect("Please enter a valid number");
                println!("Result: {}", multiply(x, y));
            }
            4 => {
                println!("You chose Division.");
                   println!("Enter a number:");
                let mut x = String::new();
                io::stdin().read_line(&mut x).expect("Failed to read line");
                let x: i64 = x.trim().parse().expect("Please enter a valid number");
                println!("Enter another number:");
                let mut y = String::new();
                io::stdin().read_line(&mut y).expect("Failed to read line");
                let y: i64 = y.trim().parse().expect("Please enter a valid number");
                println!("Result: {}", divide(x, y));
            }
            5 => {
                println!("Goodbye!");
                break;
            }
            _ => {
                println!("Invalid choice, please try again.");
            }
        }
    }
}

