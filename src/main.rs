use std::{
    collections::HashMap,
    env, fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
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
                        let path = format!("{dir}/{}", command[1]);
                        if let Ok(data) = fs::metadata(path) {
                            if data.is_file() && data.permissions().mode() & 0o111 != 0 {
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
