#[allow(unused_imports)]
use std::io::{self, Write};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use execute::Execute;

const VALID_COMMANDS : [&str; 3] = ["exit", "echo", "type"];

struct ExecutableInfo {
    full_path: String,
    command: String,
    valid: bool,
}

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

fn extract_arguments(raw_input: &str) -> &str {
    // Everything after the first word is considered arguments
    let mut parts = raw_input.splitn(2, ' ');
    parts.next(); // Skip the command
    parts.next().unwrap_or("").trim()
}

fn file_is_executable(file_path: &str) -> bool {
    let metadata = fs::metadata(file_path);
    if let Ok(meta) = metadata {
        let permissions = meta.permissions();
        if permissions.mode() & 0o111 != 0 {
            return true;
        }
    }
    false
}

fn search_executable(target: &str) -> ExecutableInfo {
    let path = std::env::var("PATH").unwrap_or(String::new());
    if !path.is_empty() {
        let paths: Vec<&str> = path.split(':').collect();
        for p in paths {
            let full_path = format!("{}/{}", p, target);
            if
                std::path::Path::new(&full_path).exists() &&
                file_is_executable(&full_path)
            {
                return ExecutableInfo {
                    full_path,
                    command: target.to_string(),
                    valid: true,
                };
            }
        }
    }
    ExecutableInfo {
        full_path: String::new(),
        command: target.to_string(),
        valid: false,
    }
}

fn check_command(input_command: &str) -> bool {
    let trimmed = input_command.trim();
    // We compare the trimmed input against the valid commands
    if VALID_COMMANDS.contains(&trimmed) {
        return true;
    } else {
        let exec_info = search_executable(trimmed);
        return exec_info.valid;
    }
}


fn echo_command(args: &str) {
    standard_print(args);
    standard_print("\n");
}

fn type_command(args: &str) {
    if VALID_COMMANDS.contains(&args) {
        standard_print(format!("{} is a shell builtin\n", args).as_str());
    } else {
        // Check if it's an executable in PATH
        let exec_info = search_executable(args);
        if exec_info.valid {
            standard_print(format!("{} is {}\n", args, exec_info.full_path).as_str());
            return;
        }
        standard_print(format!("{}: not found \n", args).as_str()); 
    }
}

fn execute_command(exec_info: &ExecutableInfo, args: &str) {
    let mut command = Command::new(&exec_info.command);

    if !args.is_empty() {
        let arg_list: Vec<&str> = args.split_whitespace().collect();
        command.args(&arg_list);
    }

    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let output = command.execute_output().unwrap();

    // Print if there is any output
    if !output.stdout.is_empty() {
        standard_print(String::from_utf8(output.stdout.clone()).unwrap().as_str());
    }
    if !output.stderr.is_empty() {
        standard_print(String::from_utf8(output.stderr.clone()).unwrap().as_str());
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
