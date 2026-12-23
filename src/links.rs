use std::fs;
use std::path::Path;

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Link {
    pub id: u32,
    pub title: String,
    pub url: String,
}

pub fn add_link(title: String, url: String) -> std::io::Result<()> {
    let mut links = load_links()?;
    let id = match links.last() {
        Some(link) => link.id + 1,
        None => 0,
    };

    links.push(Link { id, title , url });
    save_links(&links)
}

pub fn list_links() -> std::io::Result<()> {
    let links = load_links().expect("Unable to load links");
    for link in links {
        println!("#{} | {}", link.id, link.title);
        println!("{}", link.url);
        println!("");
    }

    Ok(())
}

pub fn load_links() -> std::io::Result<Vec<Link>> {
    if !Path::new("content/links.json").exists() {
        return Ok(Vec::new());
    }

    let text = fs::read_to_string("content/links.json")?;
    let links = serde_json::from_str(&text)?;

    Ok(links)
}

fn save_links(links: &[Link]) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(links)?;
    fs::write("content/links.json", text)?;

    Ok(())
}

pub fn remove_link(id: u32) -> std::io::Result<()> {
    let mut links = load_links().expect("Unable to load links");
    for i in 0..links.len() {
        if links[i].id == id {
            links.remove(i);
            break;
        }
    }
    save_links(&links)
}
