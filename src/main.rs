use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_lowercase();
        let command: Vec<&str> = input.split(" ").collect();
        match command[0] {
            "echo" => {
                let mut res = command[1].to_string();
                for i in 2..command.len() {
                    res += format!(" {}", command[i]).as_str();
                }
                println!("{res}");
            }
            "exit" => break,
            _ => println!("{}: command not found", command[0]),
        }
    }
}
