use clap::{Parser, Subcommand};

const EXAMPLES: &str = "\
Examples:
  kest init
  kest add -p \"hello\"
  kest add -l \"github\" \"https://github.com/you\"
  kest edit -n about
  kest list -p
  kest rm -p 3
  kest generate
  kest publish";

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, after_help = EXAMPLES)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Initialise new Kest site
    Init,

    /// Add a post or link
    Add(AddArgs),

    /// List all posts, links or notes
    List(ListArgs),

    /// Remove post, link or note
    Rm(RmArgs),

    /// Edit a note in $EDITOR
    Edit(EditArgs),

    /// Generate the site into build/
    Generate,

    /// Generate the site, then run the publish command set in config.json
    Publish,
}

#[derive(clap::Args, Debug)]
#[group(required = true, multiple = false)]
pub struct AddArgs {
    /// Add a post to your feed
    #[arg(short, long, value_name = "TEXT")]
    pub post: Option<String>,

    /// Add a link to your page
    #[arg(short, long, num_args = 2, value_names = ["TITLE", "URL"])]
    pub link: Option<Vec<String>>,
}

#[derive(clap::Args, Debug)]
#[group(required = true, multiple = false)]
pub struct ListArgs {
    /// List all posts on your feed
    #[arg(short, long)]
    pub posts: bool,

    /// List all links on your page
    #[arg(short, long)]
    pub links: bool,

    /// List all notes
    #[arg(short, long)]
    pub notes: bool,
}

#[derive(clap::Args, Debug)]
#[group(required = true, multiple = false)]
pub struct RmArgs {
    /// Remove post from your feed
    #[arg(short, long, value_name = "ID")]
    pub post: Option<u32>,

    /// Remove link from your feed
    #[arg(short, long, value_name = "ID")]
    pub link: Option<u32>,

    /// Remove a note
    #[arg(short, long, value_name = "NAME")]
    pub note: Option<String>,
}

#[derive(clap::Args, Debug)]
#[group(required = true, multiple = false)]
pub struct EditArgs {
    /// Edit a note, or make it if it doesn't exist
    #[arg(short, long, value_name = "NAME")]
    pub note: Option<String>,
}
