use std::{io::{self, Read, Write, stdin}, os::fd::AsFd, process::ExitCode};

use crate::{arguments::tokenize, command::execute_command, editor::Editor, history::add_to_history_file};
mod command;
mod editor;
mod arguments;
mod config;
mod history;


fn main() -> ExitCode {

    config::setup_config();

    if let Ok(og) = enable_raw_mode() {
        rush_loop();
        disable_raw_mode(&og).unwrap();
    }
    
    ExitCode::SUCCESS
}

fn rush_loop() {
    loop {
        io::stdout().write(b"\r\x1b[2K> ").unwrap();
        _ = io::stdout().flush();
        
        let (args, cmd) = rush_read_characters();
        if args.is_empty() || args.iter().all(|v| v.is_empty()) {
           continue; 
        }
        add_to_history_file(&cmd);
        // let args = tokenize(line);
        let status = rush_execute(args);

        if status == ExitCode::FAILURE { 
            // println!("")
        }
    }
}
fn rush_read_characters() -> (Vec<String>, String) {
    let mut buffer = [0u8; 1];
    let mut pending = Vec::<u8>::new();
    let mut editor = Editor {
        line: String::new(),
        cursor: 0,
        history_cursor: 0,
        input_line: String::new(),
    };
    loop {
        if stdin().read_exact(&mut buffer).is_err() {
            continue;
        }
        pending.push(buffer[0]);

        match std::str::from_utf8(&pending) {
            Ok(text) => {
                match text {
                    // End of Text / Ctrl+C
                    "\x03" => {
                        editor.reset();
                    }
                    // Terminate / Ctrl+D
                    "\x04" => {
                        std::process::exit(0);
                    }
                    // clear / Ctrl+L
                    "\x0c" => {
                        _ = execute_command(vec!["clear".to_string()]);
                    }

                    // Send to background / Ctrl+Z
                    "\x1a" => {
                        // send_current_job_to_background();
                    }
                    // Found newline sequence
                    "\r" | "\n" => {
                        let (args, can_tokenized) = tokenize(&editor.line);
                        if can_tokenized {
                            io::stdout().write("\n\r\x1b[2K".as_bytes()).unwrap();
                            return (args, editor.line);
                        } else {
                            editor.insert('\n');
                        }
                    }
                    // Backspace character
                    "\x08" | "\x7F" => {
                        editor.backspace();
                    }
                    // ASCII escape character
                    "\x1b" => {
                        read_escape(&mut editor);
                    }
                    // Add anything normal as a normal character
                    _ => {
                        for ch in text.chars() {
                            editor.insert(ch);
                        }
                        // println!("{}", text);
                    }
                }
                pending.clear();
            }
            Err(error) if error.error_len().is_none() => {
                // Unfinished UTF-8 character, read another byte
            }
            Err(_) => {
                // Invalid UTF-8 sequence
                pending.clear();
            }
        }
        redraw(&editor);
    }
}
fn read_escape(editor: &mut Editor) {
    let mut buffer = [0u8; 64];
    let Ok(n) = stdin().read(&mut buffer) else {
        return;
    };
    match &buffer[..n] {
        b"[A" => {
            editor.move_up();
        }
        b"[B" => {
            editor.move_down();
        }
        b"[C" => {
            editor.move_right();
        }
        b"[D" => {
            editor.move_left();
        }
        b"[3~" => {
            editor.delete();
        }
        _ => { return; }
    }
}
fn redraw(editor: &Editor) {
    let mut stdout = io::stdout();
    // Hide cursor
    stdout.write_all(b"\x1b[?25l").unwrap();

    // Reset line and create prompt
    stdout.write_all(b"\r\x1b[2K").unwrap();
    let prompt_width = 2;
    stdout.write_all(b"> ").unwrap();

    for c in editor.line.graphemes(true) {
        stdout.write_all(c.as_bytes()).unwrap();
    }
    
    // Get correct cursor line
    let column = prompt_width + editor.line[..editor.cursor].width() + 1;
    stdout.write_all(b"\x1b[").unwrap();
    stdout.write_all(column.to_string().as_bytes()).unwrap();
    stdout.write_all(b"G").unwrap();

    // Show cursor again
    stdout.write_all(b"\x1b[?25h").unwrap();
    stdout.flush().unwrap();
}
fn rush_execute(args: Vec<String>) -> ExitCode {
    if args.is_empty() {
        return ExitCode::FAILURE;
    }
    return command::execute_command(args);   
}


use nix::sys::termios::{self, OutputFlags, SetArg, Termios};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

fn enable_raw_mode() -> nix::Result<Termios> {
    let stdin = std::io::stdin();
    let fd = stdin.as_fd();

    let original = termios::tcgetattr(fd)?;

    let mut raw = original.clone();
    termios::cfmakeraw(&mut raw);

    raw.output_flags |= OutputFlags::OPOST | OutputFlags::ONLCR;

    termios::tcsetattr(fd, SetArg::TCSANOW, &raw)?;

    Ok(original)
}

fn disable_raw_mode(original: &Termios) -> nix::Result<()> {
    let stdin = std::io::stdin();

    termios::tcsetattr(
        stdin.as_fd(), 
        SetArg::TCSANOW, 
        original)
}