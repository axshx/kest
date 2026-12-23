use std::fs;
use std::path::Path;

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Post {
    pub id: u32,
    pub time: String,
    pub text: String,
}

pub fn add_post(text: String) -> std::io::Result<()> {
    let mut posts = load_posts()?;
    let id = match posts.last() {
        Some(post) => post.id + 1,
        None => 0,
    };
    let time = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();

    posts.push(Post { id, time, text });
    save_posts(&posts)
}

pub fn list_posts() -> std::io::Result<()> {
    let posts = load_posts().expect("Unable to load posts");
    for post in posts {
        println!("#{} | {}", post.id, post.time);
        println!("{}", post.text);
        println!("");
    }

    Ok(())
}

pub fn remove_post(id: u32) -> std::io::Result<()> {
    let mut posts = load_posts().expect("Unable to load posts");
    for i in 0..posts.len() {
        if posts[i].id == id {
            posts.remove(i);
            break;
        }
    }
    save_posts(&posts)
}

pub fn load_posts() -> std::io::Result<Vec<Post>> {
    if !Path::new("content/posts.json").exists() {
        return Ok(Vec::new());
    }

    let text = fs::read_to_string("content/posts.json")?;
    let posts = serde_json::from_str(&text)?;

    Ok(posts)
}

fn save_posts(posts: &[Post]) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(posts)?;
    fs::write("content/posts.json", text)?;

    Ok(())
}
