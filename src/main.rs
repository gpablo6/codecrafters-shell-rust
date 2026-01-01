#[allow(unused_imports)]
use std::io::{self, Write};

const VALID_COMMANDS : [&str; 2] = ["exit", "echo"];

fn standard_print(text: &str) {
    print!("{}", text);
    io::stdout().flush().unwrap();
}

fn start_line() {
    standard_print("$ ");
}

fn extract_command(input: &str) -> &str {
    // Only first word is the command
    input.split_whitespace().next().unwrap_or("")
}

fn check_command(input: &str) -> bool {
    let trimmed = input.trim();
    // We compare the trimmed input against the valid commands
    VALID_COMMANDS.contains(&trimmed)
}

fn echo_command(args: &str) {
    standard_print(args);
    standard_print("\n");
}

fn main() {
    loop {
        start_line();
        // We wait for user input here
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let command = extract_command(&input);
        // Now we match the input to know if it's a valid command
        if !check_command(&command) { 
            standard_print(format!("{}: command not found \n", input.trim()).as_str());
            continue;
        } else {
            match command {
                // Break the loop if the command is "exit"
                "exit" => break,
                // Call echo_command if the command is "echo"
                "echo" =>{
                    // Extract the arguments after "echo"
                    let args = &input[4..].trim();
                    // Call the echo_command function with the arguments
                    echo_command(args);
                }
                _ => {}
            }
        }
    }
}
