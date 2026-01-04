use std::io::{self, Write};

pub fn standard_print(text: &str) {
    print!("{}", text);
    io::stdout().flush().unwrap();
}

pub fn start_line() {
    standard_print("$ ");
}