use pathsearch::find_executable_in_path;
use std::fs::OpenOptions;
use std::io::Write;

use crate::parser::CommandLine;

pub fn is_builtin(cmd: &str) -> bool {
    matches!(cmd, "echo" | "exit" | "type" | "pwd" | "cd" )
}

pub fn run(cmd: &CommandLine) -> Option<String> {
    match cmd.name.as_str() {
        "echo" => Some(echo(&cmd)),
        "pwd" => Some(pwd()),
        "cd" => {
            cd(&cmd.args);
            None
        }
        "type" => Some(r#type(&cmd.args)),
        "exit" => std::process::exit(0),
        _ => None,
    }
}

fn echo(cmd: &CommandLine) -> String {
    // let output = cmd.args.join(" ") + "\n";
    
    // if let Some(ref file) = cmd.stdout_redirect {
    //     let mut file = if cmd.stdout_append {
    //         OpenOptions::new()
    //             .create(true)
    //             .append(true)
    //             .open(file)
    //             .unwrap()
    //     } else {
    //         OpenOptions::new()
    //             .create(true)
    //             .truncate(true)
    //             .write(true)
    //             .open(file)
    //             .unwrap()
    //     };
    //     file.write_all(output.as_bytes()).unwrap();

    //     String::new()
    // } else {
    //     output
    // }
    cmd.args.join(" ") + "\n"
}

fn pwd() -> String {
    std::env::current_dir().unwrap().display().to_string() + "\n"
}

fn cd(args: &[String]) {
    let target = if args.is_empty() || args[0] == "~" {
        std::env::var("HOME").unwrap_or("/".to_string())
    } else {
        args[0].clone()
    };

    if let Err(_) = std::env::set_current_dir(&target) {
        eprintln!("cd: {}: No such file or directory", target);
    }
}

fn r#type(args: &[String]) -> String {
    if args.is_empty() {
        return String::new();
    }

    let target = &args[0];

    if is_builtin(target) {
        format!("{} is a shell builtin\n", target)
    } else if let Some(path) = find_executable_in_path(target) {
        format!("{} is {}\n", target, path.display())
    } else {
        format!("{}: not found\n", target)
    }
}
