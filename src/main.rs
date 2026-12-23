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

custom pages? drop them in pages/ as .md
rss feed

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
use commands::{AddArgs, Args, Command, EditArgs, ListArgs, RmArgs};
use include_dir::{Dir, include_dir};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::fs;
use std::path::Path;

static THEMES: Dir = include_dir!("$CARGO_MANIFEST_DIR/themes");

#[derive(serde::Serialize, serde::Deserialize)]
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
        Command::Init => init().expect("Failed to initialise Kestrel project"),
        Command::Add(args) => run_add(args),
        Command::List(args) => run_list(args),
        Command::Rm(args) => run_rm(args),
        Command::Edit(args) => run_edit(args),
        Command::Build => build().expect("Failed to build site"),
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
    } else if args.notes {
        list_notes().expect("Failed to list notes");
    }
}

fn run_rm(args: RmArgs) {
    if let Some(id) = args.post {
        remove_post(id).expect("Failed to remove post");
    } else if let Some(id) = args.link {
        remove_link(id).expect("Failed to remove link");
    } else if let Some(name) = args.note {
        remove_note(name).expect("Failed to remove note");
    }
}

fn run_edit(args: EditArgs) {
    if let Some(name) = args.note {
        edit_note(name).expect("Failed to edit note");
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
            break;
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
            break;
        }
    }
    save_links(&links)
}

/*
 * ######## NOTE HELPERS #########
 * */

fn edit_note(name: String) -> std::io::Result<()> {
    let editor = std::env::var("EDITOR").expect("$EDITOR isn't set");
    fs::create_dir_all("content/notes/")?;
    std::process::Command::new(editor).arg(format!("content/notes/{name}.md")).status()?;

    Ok(())
}

fn list_notes() -> std::io::Result<()> {
    for name in load_notes()?.keys() {
        println!("{name}");
    }

    Ok(())
}

fn remove_note(name: String) -> std::io::Result<()> {
    fs::remove_file(format!("content/notes/{name}.md"))
}

fn load_notes() -> std::io::Result<BTreeMap<String, String>> {
    let mut notes = BTreeMap::new();
    if !Path::new("content/notes/").exists() {
        return Ok(notes);
    }

    for entry in fs::read_dir("content/notes/")? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            notes.insert(name, fs::read_to_string(&path)?);
        }
    }

    Ok(notes)
}

/*
 * ######## BUILD HELPERS #########
 * */

fn build() -> std::io::Result<()> {
    let cfg: Config = serde_json::from_str(&fs::read_to_string("config.json")?)?;
    let theme: BTreeMap<String, String> = serde_json::from_str(&fs::read_to_string(format!("themes/{}.json", cfg.theme))?)?;

    let mut css = String::from(":root {\n");
    for (key, value) in theme {
        if key.starts_with("base") {
            css += &format!("  --{key}: {value};\n");
        }
    }
    css += "}\n\n";
    css += include_str!("style.css");

    let mut links = String::new();
    for link in load_links()? {
        let url = escape(&link.url);
        let short = url.trim_start_matches("https://").trim_end_matches('/');
        links += &format!("<a href=\"{url}\"><b>{}</b><span>{short}</span></a>\n", escape(&link.title));
    }

    let mut posts = String::new();
    for post in load_posts()?.iter().rev() {
        posts += &format!(
            "<article id=\"post-{0}\"><p>{1}</p><a href=\"#post-{0}\">{2}</a></article>\n",
            post.id, escape(&post.text), escape(&post.time)
        );
    }

    let notes = load_notes()?;
    let mut menu = String::new();
    if !notes.is_empty() {
        menu += "<a href=\"#\">home</a>";
    }
    let mut content = String::new();
    for (name, text) in &notes {
        menu += &format!("<a href=\"#{0}\">{0}</a>", escape(name));
        content += &format!("<main class=\"note\" id=\"{}\" hidden>\n", escape(name));
        pulldown_cmark::html::push_html(&mut content, pulldown_cmark::Parser::new(text));
        content += "</main>\n";
    }

    let html = format!(
        include_str!("index.html"),
        title = escape(&cfg.title), about = escape(&cfg.about), menu = menu, links = links, posts = posts, notes = content
    );

    fs::create_dir_all("build/")?;
    fs::write("build/style.css", css)?;
    fs::write("build/script.js", include_str!("script.js"))?;
    fs::write("build/index.html", html)?;

    println!("built to build/index.html");
    Ok(())
}

fn escape(text: &str) -> String {
    // & first, or it re-escapes the others
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
