use crate::init::Config;
use crate::links::load_links;
use crate::notes::load_notes;
use crate::posts::load_posts;
use std::collections::BTreeMap;
use std::fs;

pub fn generate() -> std::io::Result<()> {
    let cfg: Config = serde_json::from_str(&fs::read_to_string("config.json")?)?;
    let theme: BTreeMap<String, String> = serde_json::from_str(&fs::read_to_string(format!("themes/{}.json", cfg.theme))?)?;

    let mut css = String::from(":root {\n");
    for (key, value) in theme {
        if key.starts_with("base") {
            css += &format!("  --{key}: {value};\n");
        }
    }
    css += "}\n\n";
    css += include_str!("assets/style.css");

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
        include_str!("assets/index.html"),
        title = escape(&cfg.title), about = escape(&cfg.about), menu = menu, links = links, posts = posts, notes = content
    );

    fs::create_dir_all("build/")?;
    fs::write("build/style.css", css)?;
    fs::write("build/script.js", include_str!("assets/script.js"))?;
    fs::write("build/index.html", html)?;

    println!("generated build/index.html");
    Ok(())
}

fn escape(text: &str) -> String {
    // & first, or it re-escapes the others
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
