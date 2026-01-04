use std::process::{Command, Stdio};
use execute::Execute;

use crate::prelude::*;

pub fn echo_command(args: &str) {
    standard_print(args);
    standard_print("\n");
}

pub fn type_command(args: &str) {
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

pub fn execute_command(exec_info: &ExecutableInfo, args: &str) {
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

pub fn pwd_command() {
    let current_dir = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    standard_print(format!("{}\n", current_dir.display()).as_str());
}
