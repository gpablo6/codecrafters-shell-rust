use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::prelude::*;

pub fn extract_command(input: &str) -> &str {
    // Only first word is the command
    input.split_whitespace().next().unwrap_or("")
}

pub fn extract_arguments(raw_input: &str) -> &str {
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

pub fn search_executable(target: &str) -> ExecutableInfo {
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

pub fn check_command(input_command: &str) -> bool {
    let trimmed = input_command.trim();
    // We compare the trimmed input against the valid commands
    if VALID_COMMANDS.contains(&trimmed) {
        return true;
    } else {
        let exec_info = search_executable(trimmed);
        return exec_info.valid;
    }
}
