/*
 *
kestrel init
kestrel post add "text"
kestrel post list
kestrel post search "text"
kestrel post show <id>
kestrel post rm <id>

kestrel link add "title" "url"
kestrel link list
kestrel link search "text"
kestrel link rm <id>

fn run_post(command: PostCommand) -> Result<()> {
    match command {
        PostCommand::Add { text } => add_post(text),
        PostCommand::List => list_posts(),
        PostCommand::Search { query } => search_posts(&query),
        PostCommand::Show { id } => show_post(id),
        PostCommand::Rm { id } => remove_post(id),
    }
}

fn remove_post(id: u32) -> Result<()> {
    let mut posts = load_posts()?;
    let index = find_post(&posts, id)?;
    let post = posts.items.remove(index);
    save_posts(&posts)?;
    println!("deleted post {id}: {}", preview(&post.text));
    Ok(())
}

content/
    posts.json
    links.json
    contact.json
themes/
    base16-theme-0.json
    ...
    base16-theme-n.json
config.json -> title, about, theme
build/
    html, css, js
*/

use clap::{Parser};
use std::io::{self, Write};
use std::fs;
use std::path::Path;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Initialise new Kestrel site
    #[arg(short, long)]
    init: bool,

    /// Add a post to your feed
    #[arg(short, long)]
    post: Option<String>,
    
    /// List all posts on your feed
    #[arg(short, long)]
    list: bool,
}

#[derive(serde::Serialize)]
struct Config {
    title: String,
    about: String,
    theme: String
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct Post {
    id: u32,
    time: String,
    text: String,
}

fn main() {
    let args = Args::parse();
    
    match args {
        Args { init: true, .. } => init().expect("Failed to initialise Kestrel project"),
        Args { post: Some(text), .. } => post(text).expect("Failed to create post"),
        Args { list: true, .. } => list_posts().expect("Failed to list posts"),
        _ => eprintln!("put in a command bruh")
    }
}

fn init() -> std::io::Result<()> {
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

    let cfg = Config { title: title, about: about, theme: theme };
    let text = serde_json::to_string_pretty(&cfg).expect("gg");
    fs::create_dir_all("content/")?;
    std::fs::write("config.json", text)?;

    Ok(())
}

/*
 * ######## POST HELPERS #########
 * */

fn post(text: String) -> std::io::Result<()> {
    let mut posts = load_posts()?;
    let id = match posts.last() {
        Some(post) => post.id + 1,
        None => 0,
    };
    let time = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();

    posts.push(Post { id, time, text });
    save_posts(&posts)
}

fn load_posts() -> std::io::Result<Vec<Post>> {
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

fn list_posts() -> std::io::Result<()> {
    let posts = load_posts().expect("Unable to load posts");
    for post in posts {
        println!("#{} | {}", post.id, post.time);
        println!("{}", post.text);
        println!("");
    }

    Ok(())
}
