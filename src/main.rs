/*
 *
also edit for:
--about -a
--title -t (site title)
-- post -p id, same for links

rss feed
*/

mod commands;
mod generate;
mod init;
mod links;
mod notes;
mod posts;
mod publish;
mod site;

use clap::Parser;
use commands::{AddArgs, Args, Command, EditArgs, ListArgs, RmArgs};
use generate::generate;
use init::init;
use links::{add_link, list_links, remove_link};
use notes::{edit_note, list_notes, remove_note};
use posts::{add_post, list_posts, remove_post};
use publish::publish;
use site::enter_site;

fn main() {
    let args = Args::parse();

    if !matches!(args.command, Command::Init) {
        enter_site();
    }

    match args.command {
        Command::Init => init().expect("Failed to initialise Kest project"),
        Command::Add(args) => run_add(args),
        Command::List(args) => run_list(args),
        Command::Rm(args) => run_rm(args),
        Command::Edit(args) => run_edit(args),
        Command::Generate => generate().expect("Failed to generate site"),
        Command::Publish => publish().expect("Failed to publish site"),
    }
}

fn run_add(args: AddArgs) {
    // maybe add a check to see if Kest has been initialised
    // erroring out if not with a msg to run init first
    // can check dirs, config file, etc
    if let Some(text) = args.post {
        add_post(text).expect("Failed to create post");
    } else if let Some(link) = args.link {
        // clap guarantees exactly two values (unwrap ok)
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
