use std::env;
use std::process::Command;
use std::fs::DirEntry;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;

const SHELL_BUILTINS: [&str; 3] = ["exit", "echo", "type"];

trait Entry {
    fn is_executable(&self) -> bool;
}
impl Entry for DirEntry {
    fn is_executable(self: &Self) -> bool {
        match self.metadata() {
            Ok(metadata) => {
                let mode = metadata.permissions().mode();
                mode & 0o111 != 0
            }
            Err(_) => false,
        }
    }
}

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
            _ => execute(command, args)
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
    for command in args {
        if SHELL_BUILTINS.contains(&command) {
            println!("{command} is a shell builtin")
        } else {
            match search_command_in_path(&command) {
                Some(path) => println!("{command} is {}", path),
                None => eprintln!("{}: command not found", command),
            }
        }
    }
}

fn search_command_in_path(command: &str) -> Option<String> {
    let key = "PATH";
    if let Some(paths) = env::var_os(key) {
        for path in env::split_paths(&paths) {
            if let Ok(mut read_dir) = path.read_dir() {
                if let Some(Ok(result)) = read_dir.find(|entry| match entry {
                    Ok(entry) => entry.file_name() == command && entry.is_executable(),
                    Err(_) => false,
                }) {
                    let path = result.path().display().to_string();
                    return Some(path);
                };
            }
        }
    }

    None
}

fn execute(command: &str, args: Vec<&str>) {
    let exec =Command::new(command)
        .args(args)
        .spawn();

    if let Ok(mut child) = exec {
        let _ = child.wait();
    } else {
        eprintln!("{}: command not found", command);
    }
}

