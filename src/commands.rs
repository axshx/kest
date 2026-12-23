use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Initialise new Kestrel site
    Init,

    /// Add a post or link
    Add(AddArgs),

    /// List all posts or links
    List(ListArgs),

    /// Remove post or link
    Rm(RmArgs),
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
}
