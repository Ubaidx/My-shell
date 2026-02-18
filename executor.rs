use crate::builtin;
use crate::parser::CommandLine;
use pathsearch::find_executable_in_path;
use std::fs::File;
// use std::os::unix::process;
use std::process::{Command, Stdio};
use std::os::unix::process::CommandExt;
use std::fs::OpenOptions;

pub fn execute(cmd: CommandLine) {

    if builtin::is_builtin(&cmd.name) {
        if let Some(output) = builtin::run(&cmd) {
            if let Some(ref file) = cmd.stdout_redirect {
                std::fs::write(file, &output).unwrap();
            } else {
                print!("{}", output);
            }

            if let Some(ref file) = cmd.stderr_redirect {
                std::fs::write(file, "").unwrap();
            }
        }

        return;
    }
    if let Some(full_path) = find_executable_in_path(&cmd.name) {

        let mut process = Command::new(&full_path);
        process.arg0(&cmd.name);
        process.args(&cmd.args);

        if let Some(ref file) = cmd.stdout_redirect {
            let file = if cmd.stdout_append {
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(file)
                    .unwrap()
            } else {
                OpenOptions::new()
                    .create(true)
                    .truncate(true)
                    .write(true)
                    .open(file)
                    .unwrap()
            };
            process.stdout(Stdio::from(file));
        }

        if let Some(ref file) = cmd.stderr_redirect {
            let file = File::create(file).unwrap();
            process.stderr(Stdio::from(file));
        }

        let mut child = process.spawn().unwrap();
        let _ = child.wait();
    } else {
        println!("{}: command not found", cmd.name);
    }
}
