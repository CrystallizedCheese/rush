use std::{fs, io::{ErrorKind}};

use crate::config::{RUSH_HISTORY};

pub fn read_history_file() -> String {
    let history_file_name = std::env::var(RUSH_HISTORY).unwrap();
    // let file = std::fs::read_to_string(&history_file_name)?;
    match std::fs::read_to_string(&history_file_name) {
        Ok(file) => {
            return file;
        }
        Err(err) => {
            match err.kind() {
                ErrorKind::NotFound => {
                    fs::File::create(&history_file_name).unwrap();
                    return String::new();
                }
                _ => {
                    panic!("history: error reading history file at '{}': {}", history_file_name, err);
                }
            }
        }
    }
}
pub fn add_to_history_file(line: &String) {
    let mut current_history = read_history_file();
    current_history += line;
    current_history += "\n";
    let history_path = std::env::var(RUSH_HISTORY).unwrap();
    fs::write(history_path, current_history).unwrap();
}