use std::env;
use std::io::{self, Write};

const SHELL_BUILTINS: [&str; 3] = ["exit", "echo", "type"];

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let (command, args) = get_command_and_args(input.trim());

        match command {
            "" => continue,
            "exit" => break,
            "echo" => echo(args),
            "type" => r#type(args),
            _ => {
                eprintln!("{}: command not found", command)
            }
        }
    }
}

fn get_command_and_args(input: &str) -> (&str, Vec<&str>) {
    let mut args: Vec<&str> = input.split(' ').collect();
    let command = args.remove(0);
    (command, args)
}

fn echo(args: Vec<&str>) {
    for item in args {
        print!("{} ", item);
    }
    println!("");
}

fn r#type(args: Vec<&str>) {
    for item in args {
        if SHELL_BUILTINS.contains(&item) {
            println!("{item} is a shell builtin");
        } else {
            println!("{item}: command not found");
        }
    }
}

fn get_dirs_from_path_env_var() {
    let key = "PATH";
    match env::var_os(key) {
        Some(_dirs) => todo!(),
        None => {}
    }
}
