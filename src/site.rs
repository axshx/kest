use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

fn site_file() -> PathBuf {
    env::home_dir().expect("No home directory").join(".config/kest/site")
}

pub fn enter_site() {
    if Path::new("config.json").exists() && Path::new("content").exists() {
        return;
    }

    let Ok(path) = fs::read_to_string(site_file()) else {
        eprintln!("no site yet, run `kest init` first");
        process::exit(1);
    };

    if env::set_current_dir(path.trim()).is_err() {
        eprintln!("site folder is missing, fix the path in ~/.config/kest/site");
        process::exit(1);
    }
}

pub fn save_site() -> std::io::Result<()> {
    let file = site_file();
    // keep the first site unless its folder is gone
    if fs::read_to_string(&file).is_ok_and(|path| Path::new(path.trim()).exists()) {
        return Ok(());
    }

    fs::create_dir_all(file.parent().unwrap())?; // path always has a parent
    fs::write(file, env::current_dir()?.display().to_string())
}
