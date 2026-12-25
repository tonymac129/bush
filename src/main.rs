use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        command = command.trim().to_lowercase();
        match command.as_str() {
            "exit" => break,
            _ => (),
        }
        println!("{}: command not found", command);
    }
}
