use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn site_file() -> PathBuf {
    env::home_dir().expect("No home directory").join(".config/kest/site")
}

pub fn enter_site() {
    if Path::new("config.json").exists() && Path::new("content").exists() {
        return;
    }

    let path = fs::read_to_string(site_file()).expect("No site yet, run kest init first");
    env::set_current_dir(path.trim()).expect("Site folder is missing, fix the path in ~/.config/kest/site");
}

pub fn save_site() -> std::io::Result<()> {
    let file = site_file();
    // keep the first site unless its folder is gone
    if fs::read_to_string(&file).is_ok_and(|path| Path::new(path.trim()).exists()) {
        return Ok(());
    }

    fs::create_dir_all(file.parent().unwrap())?;
    fs::write(file, env::current_dir()?.display().to_string())
}
