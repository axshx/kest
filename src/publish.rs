use crate::generate::generate;
use crate::init::Config;
use std::fs;
use std::process::{self, Command};

pub fn publish() -> std::io::Result<()> {
    generate()?;

    let cfg: Config = serde_json::from_str(&fs::read_to_string("config.json")?)?;
    let Some(cmd) = cfg.publish else {
        println!("no publish command in config.json, nothing else to do");
        return Ok(());
    };

    let status = Command::new("sh").arg("-c").arg(cmd).status()?;
    if !status.success() {
        eprintln!("publish command failed, run `kest publish` to retry");
        process::exit(1);
    }

    Ok(())
}
