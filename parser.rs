pub struct CommandLine {
    pub name: String,
    pub args: Vec<String>,
    pub stdout_redirect: Option<String>,
    pub stderr_redirect: Option<String>,
    pub stdout_append: bool,
}

pub fn parse_command(input: &str) -> CommandLine {
    let mut args = Vec::new();
    let mut current = String::new();

    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escaped = false;

    for c in input.chars() {
        if escaped {
            current.push(c);
            escaped = false;
            continue;
        }

        match c {
            '\\' if !in_single_quote => {
                escaped = true;
            }

            '\'' if !in_double_quote => {
                in_single_quote = !in_single_quote;
            }

            '"' if !in_single_quote => {
                in_double_quote = !in_double_quote;
            }

            ' ' if !in_single_quote && !in_double_quote => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
            }

            _ => {
                current.push(c);
            }
        }
    }

    if !current.is_empty() {
        args.push(current);
    };
        let mut stdout_append = false;

    if args.is_empty() {
        return CommandLine {
            name: String::new(),
            args: Vec::new(),
            stdout_redirect: None,
            stderr_redirect: None,
            stdout_append,
        };
    };

    let name = args[0].clone();

    let mut args_vec = args[1..].to_vec();

    let mut stdout_redirect: Option<String> = None;
    let mut stderr_redirect: Option<String> = None;

    let mut i = 0;

    while i < args_vec.len() {
        match args_vec[i].as_str() {
            ">>" => {
                if i + 1 < args_vec.len() {
                    
                    stdout_append = true;
                    
                    stdout_redirect = Some(args_vec[i + 1].clone());
                    args_vec.drain(i..=i + 1);
                    continue;
                }
            }

            ">" | "1>" => {
                if i + 1 < args_vec.len() {

                    stdout_append = false;
                    stdout_redirect = Some(args_vec[i + 1].clone());
                    args_vec.drain(i..=i+1);
                    continue;
                }
            }

            "2>" => {
                if i + 1 < args_vec.len() {
                    stderr_redirect = Some(args_vec[i + 1].clone());
                    args_vec.drain(i..=i + 1);
                    continue;
                }
            }

            _ => {}
        }
        i += 1;
    }

    CommandLine {
        name,
        args: args_vec,
        stdout_redirect,
        stderr_redirect,
        stdout_append,
    }
}
