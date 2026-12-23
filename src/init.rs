use include_dir::{Dir, include_dir};
use std::io::{self, Write};
use std::fs;
use std::path::Path;

static THEMES: Dir = include_dir!("$CARGO_MANIFEST_DIR/themes");

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub title: String,
    pub about: String,
    pub theme: String
}

pub fn init() -> std::io::Result<()> {
    println!("Enter site title:");

    io::stdout().flush().unwrap();
    let mut title = String::new();
    io::stdin().read_line(&mut title).expect("Failed to read line");

    println!("Enter site about:");
    io::stdout().flush().unwrap();
    let mut about = String::new();
    io::stdin().read_line(&mut about).expect("Failed to read line");

    println!("Enter site theme:");
    io::stdout().flush().unwrap();
    let mut theme = String::new();
    io::stdin().read_line(&mut theme).expect("Failed to read line");

    let cfg = Config { title: title.trim().to_string(), about: about.trim().to_string(), theme: theme.trim().to_string() };
    let text = serde_json::to_string_pretty(&cfg).expect("gg");
    fs::create_dir_all("content/")?;
    std::fs::write("config.json", text)?;

    fs::create_dir_all("themes/")?;
    for file in THEMES.files() {
        let path = Path::new("themes/").join(file.path());
        // keep themes people have edited
        if !path.exists() {
            fs::write(path, file.contents())?;
        }
    }

    Ok(())
}
