use std::{io::{self, Write}, process::ExitCode};

use crate::{history::add_to_history_file, raw_handler::{disable_raw_mode, enable_raw_mode}, terminal::read_characters};
mod command;
mod editor;
mod arguments;
mod config;
mod history;
mod terminal;
mod raw_handler;

fn main() -> ExitCode {

    config::setup_config();

    if let Ok(og) = enable_raw_mode() {
        main_loop();
        disable_raw_mode(&og).unwrap();
    }
    
    ExitCode::SUCCESS
}

fn main_loop() {
    loop {
        io::stdout().write(b"\r\x1b[2K> ").unwrap();
        _ = io::stdout().flush();
        
        let (args, cmd) = read_characters();
        if args.is_empty() || args.iter().all(|v| v.is_empty()) {
           continue; 
        }
        add_to_history_file(&cmd);
        let status = execute(args);

        if status == ExitCode::FAILURE { 
            // println!("")
        }
    }
}
fn execute(args: Vec<String>) -> ExitCode {
    if args.is_empty() {
        return ExitCode::FAILURE;
    }
    return command::execute_command(args);   
}
