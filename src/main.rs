use std::{
    collections::HashMap,
    env, fs,
    io::{self, Write},
};

fn main() {
    let commands = HashMap::from([("echo", 1), ("type", 1), ("exit", 1)]);
    let paths = env::var("PATH").unwrap();
    let paths: Vec<&str> = paths.split(":").collect();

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
            "type" => println!(
                "{}{}",
                command[1],
                if commands.get(command[1]).is_some() {
                    " is a shell builtin".to_string()
                } else {
                    let mut res = String::from(": not found");
                    'search: for dir in &paths {
                        let Ok(entries) = fs::read_dir(dir) else {
                            continue;
                        };
                        for entry in entries {
                            let entry = entry.unwrap();
                            if entry.file_name().to_str() == Some(command[1]) {
                                res = format!(" is {dir}/{}", command[1]);
                                break 'search;
                            }
                        }
                    }
                    res
                }
            ),
            "exit" => break,
            _ => println!("{}: command not found", command[0]),
        }
    }
}
