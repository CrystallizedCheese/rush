
pub const CONFIG_DIR: &str = "RUSH_CONFIG_DIR";
pub const RUSH_HISTORY: &str = "RUSH_HISTORY";

pub fn setup_config() {
    let config_dir = match std::env::home_dir() {
        Some(dir) => {
            let config_dir = dir.into_string().unwrap() + "/.config/rush";
            if !std::fs::exists(&config_dir).unwrap() {
                std::fs::create_dir(&config_dir).unwrap();
            }
            config_dir
        }
        None => {
            println!("Could not find home directory!");
            std::process::exit(1);
        }
    };
    unsafe {
        std::env::set_var(CONFIG_DIR, &config_dir);
        std::env::set_var(RUSH_HISTORY, config_dir + "/rush_history");
    };
}