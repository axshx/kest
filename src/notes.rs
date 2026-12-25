use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub fn edit_note(name: String) -> std::io::Result<()> {
    let Ok(editor) = std::env::var("EDITOR") else {
        eprintln!("$EDITOR isn't set");
        std::process::exit(1);
    };
    fs::create_dir_all("content/notes/")?;
    std::process::Command::new(editor).arg(format!("content/notes/{name}.md")).status()?;

    Ok(())
}

pub fn list_notes() -> std::io::Result<()> {
    for name in load_notes()?.keys() {
        println!("{name}");
    }

    Ok(())
}

pub fn remove_note(name: String) -> std::io::Result<()> {
    fs::remove_file(format!("content/notes/{name}.md"))
}

pub fn load_notes() -> std::io::Result<BTreeMap<String, String>> {
    let mut notes = BTreeMap::new();
    if !Path::new("content/notes/").exists() {
        return Ok(notes);
    }

    for entry in fs::read_dir("content/notes/")? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            // unwrap is ok because ext == "md"
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            notes.insert(name, fs::read_to_string(&path)?);
        }
    }

    Ok(notes)
}
