#[allow(unused_imports)]
use std::io::{self, Write};

const VALID_COMMANDS : [&str; 3] = ["exit", "echo", "type"];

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

fn extract_arguments(input: &str) -> &str {
    // Everything after the first word is considered arguments
    let mut parts = input.splitn(2, ' ');
    parts.next(); // Skip the command
    parts.next().unwrap_or("").trim()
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

fn type_command(args: &str) {
    // Check if it's a valid command
    if check_command(args) {
        standard_print(format!("{} is a shell builtin\n", args).as_str());
    } else {
        standard_print(format!("{}: not found \n", args).as_str()); 
    }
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
                "echo" =>{
                    // Extract the arguments after "echo"
                    let args = extract_arguments(&input);
                    // Call the echo_command function with the arguments
                    echo_command(args);
                },
                "type" => {
                    // Extract the arguments after "type"
                    let args = extract_arguments(&input);
                    // Call the type_command function with the arguments
                    type_command(args);
                },
                _ => {}
            }
        }
    }
}
