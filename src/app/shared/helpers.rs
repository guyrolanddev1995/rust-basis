use std::io;
use std::io::Write;

fn clear_buffer() {
    io::stdout().flush().expect("Failed to flush stdout");
}

pub fn read_line() -> String {
    let mut input = String::new();
    clear_buffer();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

pub fn read_i32(prompt: &str) -> i32 {
    print!("{}", prompt);
    clear_buffer();

    loop {
        let input = read_line();

        match input.parse::<i32>(){
            Ok(n) => return n,
            Err(_) => {
                println!("Invalid input, please enter a valid integer");
                clear_buffer();
            }
        }
    }
}

pub fn read_string(prompt: &str) -> String {
    print!("{}", prompt);
    clear_buffer();
    read_line()
}

pub fn read_optional_i32(prompt: &str) -> Option<i32> {
    print!("{}", prompt);
    clear_buffer();

    let input = read_line();

    if input.is_empty() {
        None
    } else {
        match input.parse::<i32>(){
            Ok(n) => Some(n),
            Err(_) => {
                println!("Invalid input, please enter a valid integer");
                None
            }
        }
    }
}