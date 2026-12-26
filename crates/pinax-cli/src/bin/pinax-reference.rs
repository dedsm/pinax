#[path = "../args.rs"]
#[allow(dead_code)]
mod args;

use std::collections::BTreeMap;

use clap::CommandFactory;
use clap_markdown::{MarkdownOptions, help_markdown_command_custom};
use pinax_config::registry::KeysTable;
use pinax_kernel::manual_table::ManualTable;
use pinax_lifecycle::manual::{every_field, unsettable_fields};

const MADE_BY: &str = "scripts/dev conform site-reference --write";

fn page(title: &str, description: &str, body: &str) -> String {
    let made =
        format!("<!-- Made by {MADE_BY} from what Pinax declares; checked by scripts/dev check. Never edit. -->");
    format!("---\ntitle: {title}\ndescription: {description}\n---\n\n{made}\n\n{}\n", body.trim())
}

fn as_a_line(line: &str) -> String {
    let nested = line.strip_prefix("## ").filter(|name| name.split(' ').count() > 2);
    let line = nested.map_or_else(|| line.to_owned(), |name| format!("### {name}"));
    let parts = line.split('`').enumerate();
    let parts = parts.map(|(at, part)| if at % 2 == 0 { part.replace('<', "&lt;") } else { part.to_owned() });
    parts.collect::<Vec<_>>().join("`").replace("###### **", "**")
}

fn commands() -> String {
    let options = MarkdownOptions::new().show_footer(false).show_table_of_contents(false);
    let said = help_markdown_command_custom(&args::Cli::command(), &options);
    let commands = said.lines().skip_while(|line| !line.starts_with("## "));
    commands.map(as_a_line).collect::<Vec<_>>().join("\n")
}

fn main() {
    let unsettable = unsettable_fields().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
    let pages = BTreeMap::from([
        ("commands.md", page("Commands", "Every pinax command, with its arguments and its flags.", &commands())),
        (
            "fields.md",
            page(
                "Page fields",
                "Every field a page's frontmatter can have, where it is allowed and what it takes.",
                &format!(
                    "A page begins with these, between two lines of `---`. `pinax set` writes one, and refuses a value it \
                     does not take. It does not write these, which Pinax keeps, another command writes, or you \
                     write in the page itself: \
                     {unsettable}.\n\n{}",
                    every_field().markdown()
                ),
            ),
        ),
        (
            "settings.md",
            page(
                "Settings",
                "Every setting of a store, with its default.",
                &format!(
                    "They are in `pinax.toml`, in the store. One marked `local.toml` can be, or is only, in \
                     `~/.config/pinax/local.toml`, which is this machine's alone. `pinax config` shows the ones in \
                     force.\n\n{}",
                    KeysTable.table().markdown()
                ),
            ),
        ),
    ]);
    println!("{}", serde_json::to_string_pretty(&pages).expect("pages are text"));
}
