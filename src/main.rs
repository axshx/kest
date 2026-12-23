/*
 *
kestrel init
kestrel post add "text"
kestrel post list
kestrel post search "text" (grep/rg also work)
kestrel post show <id> (overlap w search)
kestrel post rm <id>

kestrel link add "title" "url"
kestrel link list
kestrel link search "text"
kestrel link rm <id>

also edit for:
--about -a
--title -t (site title)
-- post -p id, same for links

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

mod commands;

use clap::Parser;
use commands::{AddArgs, Args, Command, ListArgs, RmArgs};
use std::io::{self, Write};
use std::fs;
use std::path::Path;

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

#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct Link {
    id: u32,
    title: String,
    url: String,
}

fn main() {
    let args = Args::parse();
    
    match args.command {
        Some(Command::Init) => init().expect("Failed to initialise Kestrel project"),
        Some(Command::Add(args)) => run_add(args),
        Some(Command::List(args)) => run_list(args),
        Some(Command::Rm(args)) => run_rm(args),
        None => eprintln!("put in a command bruh")
    }
}

fn run_add(args: AddArgs) {
    // maybe add a check to see if Kestrel has been initialised
    // erroring out if not with a msg to run init first
    // can check dirs, config file, etc
    if let Some(text) = args.post {
        add_post(text).expect("Failed to create post");
    } else if let Some(link) = args.link {
        // clap guarantees exactly two values
        let [title, url] = link.try_into().unwrap();
        add_link(title, url).expect("Failed to add link");
    }
}

fn run_list(args: ListArgs) {
    if args.posts {
        list_posts().expect("Failed to list posts");
    } else if args.links {
        list_links().expect("Failed to list links");
    }
}

fn run_rm(args: RmArgs) {
    if let Some(id) = args.post {
        remove_post(id).expect("Failed to remove post");
    } else if let Some(id) = args.link {
        remove_link(id).expect("Failed to remove link");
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

    let cfg = Config { title: title.trim().to_string(), about: about.trim().to_string(), theme: theme.trim().to_string() };
    let text = serde_json::to_string_pretty(&cfg).expect("gg");
    fs::create_dir_all("content/")?;
    std::fs::write("config.json", text)?;

    Ok(())
}

/*
 * ######## POST HELPERS #########
 * */

fn add_post(text: String) -> std::io::Result<()> {
    let mut posts = load_posts()?;
    let id = match posts.last() {
        Some(post) => post.id + 1,
        None => 0,
    };
    let time = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();

    posts.push(Post { id, time, text });
    save_posts(&posts)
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

fn remove_post(id: u32) -> std::io::Result<()> {
    let mut posts = load_posts().expect("Unable to load posts");
    for i in 0..posts.len() {
        if posts[i].id == id {
            posts.remove(i);
        }
    }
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

/*
 * ######## LINK HELPERS #########
 * */

fn add_link(title: String, url: String) -> std::io::Result<()> {
    let mut links = load_links()?;
    let id = match links.last() {
        Some(link) => link.id + 1,
        None => 0,
    };

    links.push(Link { id, title , url });
    save_links(&links)
}

fn list_links() -> std::io::Result<()> {
    let links = load_links().expect("Unable to load links");
    for link in links {
        println!("#{} | {}", link.id, link.title);
        println!("{}", link.url);
        println!("");
    }

    Ok(())
}

fn load_links() -> std::io::Result<Vec<Link>> {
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

fn remove_link(id: u32) -> std::io::Result<()> {
    let mut links = load_links().expect("Unable to load links");
    for i in 0..links.len() {
        if links[i].id == id {
            links.remove(i);
        }
    }
    save_links(&links)
}
