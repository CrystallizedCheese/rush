use std::{env, io::{self, ErrorKind, Write}, process::ExitCode, str::FromStr};

use crate::history::read_history_file;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Exit,
    Cd,
    Pwd,
    Export,
    Env,
    Set,
    Unset,
    Type,
    History,
    Help,
}
impl FromStr for Command {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "exit" => Ok(Self::Exit),
            "cd" => Ok(Self::Cd),
            "pwd" => Ok(Self::Pwd),
            "export" => Ok(Self::Export),
            "env" => Ok(Self::Env),
            "set" => Ok(Self::Set),
            "unset" => Ok(Self::Unset),
            "type" => Ok(Self::Type),
            "history" => Ok(Self::History),
            "help" => Ok(Self::Help),
            _ => Err(())
        }
    }
}

pub fn execute_command(args: Vec<String>) -> ExitCode {
    if let Ok(cmd) = Command::from_str(args[0].as_str()) {
        return execute_builtin_command(cmd, args);
    }

    let mut cmd = std::process::Command::new(args[0].clone());
    if args.len() > 1 {
        cmd.args(args[1..args.len()].iter());
    }
    io::stdout().write_all(b"\r\x1b[2K").unwrap();
    io::stdout().flush().unwrap();
    
    if let Ok(mut child) = cmd.spawn() {
        let _ = child.wait();
        // println!("Command was executed successfully!");
    } else {
        let unknown_command = args[0].clone();
        println!("rush: Unknown command: {unknown_command:x?}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
fn execute_builtin_command(cmd: Command, args: Vec<String>) -> ExitCode {
    match cmd {
        Command::Exit => std::process::exit(0),
        Command::Cd => execute_cd(args),
        Command::Pwd => execute_pwd(args),
        Command::Export => execute_export(args),
        Command::Env => execute_env(args),
        Command::Set => execute_set(args),
        Command::Unset => execute_unset(args),
        Command::Type => execute_type(args),
        Command::History => execute_history(args),
        Command::Help => execute_help(args),
    }
}
fn execute_help(_args: Vec<String>) -> ExitCode {
    println!("Rush is a simple rust shell!");
    return ExitCode::SUCCESS;
}
fn execute_type(args: Vec<String>) -> ExitCode {
    if args.len() != 2 {
        println!("type: expected only 1 argument; got {}", args.len() - 1);
        return ExitCode::FAILURE;
    }
    match args[1].as_str() {
        "exit" => println!("exit is a builtin"),
        "cd" => println!("cd is a builtin"),
        "pwd" => println!("pwd is a builtin"),
        "export" => println!("export is a builtin"),
        "env" => println!("env is a builtin"),
        "set" => println!("set is a builtin"),
        "unset" => println!("unset is a builtin"),
        "type" => println!("type is a builtin"),
        "history" => println!("history is a builtin"),
        "help" => println!("help is a builtin"),
        _ => {
            println!("{} is not a builtin", args[1])
        },
    }

    return ExitCode::SUCCESS;
}
fn execute_history(_args: Vec<String>) -> ExitCode {
    let lines = read_history_file();
    print!("{lines}");

    return ExitCode::SUCCESS;
}
fn execute_env(args: Vec<String>) -> ExitCode {
    if args.len() == 1 {
        for (key, value) in env::vars_os() {
            println!("{}={}", key.display(), value.display());
        }
        return ExitCode::SUCCESS;
    }

    return ExitCode::SUCCESS;
}
fn execute_export(args: Vec<String>) -> ExitCode {
    if args.len() == 1 { return execute_env(args); }
    if args.len() != 2 {
        println!("export: expected only 0 or 1 arguments; get {}", args.len() - 1);
        return ExitCode::FAILURE;
    }

    let second_args: Vec<&str> = args[1].split('=').collect();
    if second_args.len() != 2 {
        println!("export: expected only one \'=\'; found {}", second_args.len() - 1);
        return ExitCode::FAILURE;
    }
    unsafe {
        env::set_var(second_args[0], second_args[1]) 
    };
    return ExitCode::SUCCESS;
}
fn execute_set(args: Vec<String>) -> ExitCode {
    if args.len() <= 1 || args.len() >= 4 {
        println!("set: expected at least 1 or 2 arguments; got {}", args.len() - 1);
        return ExitCode::FAILURE;
    }
    for arg in args.iter() {
        if arg.contains('=') {
            println!("set: invalid argument name: arguments cannot contain \'=\'");
            return ExitCode::FAILURE;
        }
    }
    if args.len() == 2 {
        unsafe {
            env::set_var(args[1].clone(), "");
        }
        return ExitCode::SUCCESS;
    }
    unsafe {
        env::set_var(args[1].clone(), args[2].clone()) 
    };

    return ExitCode::SUCCESS;
}
fn execute_unset(args: Vec<String>) -> ExitCode {
    if args.len() != 2 {
        println!("unset: expected only 1 arguments; got {}", args.len() - 1);
        return ExitCode::FAILURE;
    }
    for arg in args.iter() {
        if arg.contains('=') {
            println!("unset: invalid argument name: arguments cannot contain \'=\'");
            return ExitCode::FAILURE;
        }
    }
    unsafe {
        env::remove_var(args[1].clone());
    }

    return ExitCode::SUCCESS;
}
fn execute_pwd(args: Vec<String>) -> ExitCode {
    if args.len() != 1 {
        println!("pwd: expected 0 arguments; got {}", args.len() - 1);
        return ExitCode::FAILURE;
    }

    println!("{}", env::current_dir().unwrap().to_str().unwrap());
    return ExitCode::SUCCESS;
}
fn execute_cd(args: Vec<String>) -> ExitCode {
    if args.len() == 1 {
        match std::env::home_dir() {
            Some(dir) => { 
                std::env::set_current_dir(dir).unwrap(); 
            }
            None => { 
                println!("No home path found!");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        println!("rush: cd must take one argument only");
        return  ExitCode::FAILURE;
    }
    let path = args[1].clone();
    match std::env::set_current_dir(path.clone()) {
        Ok(_) => return ExitCode::SUCCESS,
        Err(err) => match err.kind() {
            ErrorKind::NotFound => {
                println!("cd: directory not found: \'{path}\'");
                return ExitCode::FAILURE; 
            },
            ErrorKind::NotADirectory => {
                println!("cd: \'{path}\' is not a directory");
                return ExitCode::FAILURE; 
            },
            ErrorKind::PermissionDenied => {
                println!("cd: permission denied: \'{path}\'");
                return ExitCode::FAILURE; 
            },
            _ => {
                println!("cd: \'{path}\' produced unhandled error: {err}");
                return ExitCode::FAILURE; 
            }
        }
    }
}