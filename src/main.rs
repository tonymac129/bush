use std::io::{self, Write};

fn main() {
    print!("$ ");
    io::stdout().flush().unwrap();
    let mut command = String::from("");
    io::stdin().read_line(&mut command).unwrap();
    command = command.trim().to_string();
    println!("{}: command not found", command);
}
