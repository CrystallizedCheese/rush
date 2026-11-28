use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, PartialEq)]
enum QuoteMode {
    None,
    Single,
    Double,
}
fn get_env_var(var: &String) -> String {
    std::env::var(var).unwrap_or(String::new())
}
pub fn tokenize(line: &String) -> (Vec<String>, bool) {
    let mut new = String::new();
    let mut args = Vec::<String>::new();
    let mut var = String::new();
    let mut quote = QuoteMode::None;
    let mut arg_started = false;
    let mut var_started = false;
    let mut should_escape = false;

    for c in line.graphemes(true) {
        if should_escape {
            new.push_str(c);
            should_escape = false;
            continue;
        }
        match (quote, c) {
            (QuoteMode::None, "\\") => {
                should_escape = true;
                continue;
            }
            (QuoteMode::None, "\'") => {
                arg_started = true;
                quote = QuoteMode::Single;
                if var_started {
                    var_started = false;
                    if var.len() > 0 {
                        new += &get_env_var(&var);
                        var.clear();
                    }
                }
            }
            (QuoteMode::Single, "\'") => {
                quote = QuoteMode::None;
                arg_started = false;
                args.push(new.clone());
                new.clear();
            }
            (QuoteMode::Double, "\'") => {
                if var_started {
                    var_started = false;
                    if var.len() > 0 {
                        new += &get_env_var(&var);
                        var.clear();
                    }
                }
                new.push_str(c);
            }
            (QuoteMode::None, "\"") => {
                arg_started = true;
                quote = QuoteMode::Double;
                if var_started {
                    var_started = false;
                    if var.len() > 0 {
                        new += &get_env_var(&var);
                        var.clear();
                    }
                }
            }
            (QuoteMode::Double, "\"") => {
                quote = QuoteMode::None;
                if var_started {
                    var_started = false;
                    if var.len() > 0 {
                        new += &get_env_var(&var);
                        var.clear();
                    }
                }
                arg_started = false;
                args.push(new.clone());
                new.clear();
            }
            (QuoteMode::None, "$") => {
                var_started = true;
                continue;
            }
            (QuoteMode::Double, "$") => {
                var_started = true;
                continue;
            }
            (QuoteMode::None, "{") => {
                if !var_started {
                    new.push_str(c);
                }
            }
            (QuoteMode::Double, "{") => {
                if !var_started {
                    new.push_str(c);
                }
            }
            (QuoteMode::None, "}") => {
                if !var_started {
                    new.push_str(c);
                    continue;
                }
                var_started = false;
                if var.len() > 0 {
                    new += &get_env_var(&var);
                    var.clear();
                }

            }
            (QuoteMode::Double, "}") => {
                if !var_started {
                    new.push_str(c);
                    continue;
                }
                var_started = false;
                if var.len() > 0 {
                    new += &get_env_var(&var);
                    var.clear();
                }
            }
            (QuoteMode::None, " ") => {
                if var_started {
                    var_started = false;
                    if var.len() > 0 {
                        new += &get_env_var(&var);
                        var.clear();
                    }
                }
                arg_started = false;
                args.push(new.clone());
                new.clear();
            }
            (QuoteMode::Double, " ") => {
                if var_started {
                    var_started = false;
                    if var.len() > 0 {
                        new += &get_env_var(&var);
                        var.clear();
                    }
                }
                new.push_str(c);
            }
            _ => {
                if var_started {
                    var.push_str(c);
                } else {
                    new.push_str(c);
                }
            }
        }
    }
    if var_started {
        new += &get_env_var(&var);
        var.clear();
    }
    args.push(new);
    if quote == QuoteMode::None {
        for arg in args.iter_mut() {
            if arg.as_str() == "~" {
                *arg = get_env_var(&String::from("HOME"));
            } else if arg.starts_with("~/") {
                *arg = get_env_var(&String::from("HOME")) + &arg[1..];
            }
            // println!("{arg}");
        }
    }
    
    (args, quote == QuoteMode::None)
}