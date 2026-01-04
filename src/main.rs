use std::io;

mod commands;
mod common;
mod constants;
mod prelude;
mod utils;

use crate::prelude::*;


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
                    // Args is whatever sholuld be echoed
                    let args = extract_arguments(&input);
                    // Call the echo_command function with the arguments
                    echo_command(&args);
                },
                "type" => {
                    // Args is the expected command to check
                    let args = extract_arguments(&input);
                    // Call the type_command function with the arguments
                    type_command(&args);
                },
                "pwd" => {
                    pwd_command();
                },
                _ => {
                    // We have verify that command is an executable in PATH
                    // So we can safely run it
                    let args: &str = extract_arguments(&input);
                    let exec_info = search_executable(&command);
                    execute_command(&exec_info, args);
                }
            }
        }
    }
}
