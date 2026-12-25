use crate::site::save_site;
use include_dir::{Dir, include_dir};
use std::io::self;
use std::fs;
use std::path::Path;
use std::process::Command;

static THEMES: Dir = include_dir!("$CARGO_MANIFEST_DIR/themes");

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub title: String,
    pub about: String,
    pub theme: String,
    pub publish: Option<String>,
}

pub fn init() -> std::io::Result<()> {
    println!("Enter site title:");

    let mut title = String::new();
    io::stdin().read_line(&mut title)?;

    println!("Enter site about:");
    let mut about = String::new();
    io::stdin().read_line(&mut about)?;

    println!("Enter site theme:");
    let mut theme = String::new();
    io::stdin().read_line(&mut theme)?;

    println!("Add a docker-compose.yml to serve the site with docker? [y/N]");
    let mut compose = String::new();
    io::stdin().read_line(&mut compose)?;

    let cfg = Config {
        title: title.trim().to_string(),
        about: about.trim().to_string(),
        theme: theme.trim().to_string(),
        // ; so a retry with nothing to commit still pushes
        publish: Some("git add -A; git commit -m 'new post'; git push".to_string()),
    };
    let text = serde_json::to_string_pretty(&cfg)?;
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

    if compose.trim().eq_ignore_ascii_case("y") && !Path::new("docker-compose.yml").exists() {
        fs::write("docker-compose.yml", include_str!("assets/docker-compose.yml"))?;
    }

    Command::new("git").args(["init", "-b", "main"]).status()?;

    save_site()
}
