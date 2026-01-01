#[allow(unused_imports)]
use std::io::{self, Write};

const VALID_COMMANDS : [&str; 1] = ["exit"];

fn standard_print(text: &str) {
    print!("{}", text);
    io::stdout().flush().unwrap();
}

fn start_line() {
    standard_print("$ ");
}

fn check_command(input: &str) -> bool {
    let trimmed = input.trim();
    // We compare the trimmed input against the valid commands
    VALID_COMMANDS.contains(&trimmed)
}

fn main() {
    loop {
        start_line();
        // We wait for user input here
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        // Now we match the input to know if it's a valid command
        if !check_command(&input) {
            standard_print(format!("{}: command not found", input.trim()).as_str());
            // Print a new line after the error message
            standard_print("\n");
            continue;
        } else {
            match input.trim() {
                // Break the loop if the command is "exit"
                "exit" => break,
                _ => {}
            }
        }
    }
}
