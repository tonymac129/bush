use std::{
    collections::HashMap,
    env, fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    process::Command,
};

fn main() {
    let commands = HashMap::from([("echo", 1), ("type", 1), ("exit", 1), ("pwd", 1), ("cd", 1)]);
    let paths = env::var("PATH").unwrap();
    let home = env::var("HOME").unwrap();
    let paths: Vec<&str> = paths.split(":").collect();

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_string();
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
                    res = if let Some(s) = is_executable(command[1], &paths) {
                        " is ".to_string() + &s.1
                    } else {
                        res
                    };
                    res
                }
            ),
            "pwd" => println!("{}", env::current_dir().unwrap().display().to_string()),
            "cd" => match env::set_current_dir(command[1].replace("~", &home)) {
                Ok(_) => (),
                Err(_) => println!("cd: {}: No such file or directory", command[1]),
            },
            "exit" => break,
            _ => {
                if let Some(program) = is_executable(command[0], &paths) {
                    Command::new(program.0)
                        .args(command[1..command.len()].iter())
                        .status()
                        .expect("failed to run program");
                } else {
                    println!("{}: command not found", command[0]);
                }
            }
        }
    }
}

fn is_executable(program: &str, paths: &Vec<&str>) -> Option<(String, String)> {
    let mut res = (String::new(), String::new());
    'search: for dir in paths {
        let path = format!("{dir}/{}", program);
        if let Ok(data) = fs::metadata(path) {
            if data.is_file() && data.permissions().mode() & 0o111 != 0 {
                res = (program.to_string(), format!("{dir}/{}", program));
                break 'search;
            }
        }
    }
    if res.0.len() > 0 { Some(res) } else { None }
}
