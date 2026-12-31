use std::collections::BTreeMap;
use std::iter;
use std::path::Path;
use std::process::ExitCode;
use std::sync::LazyLock;

use brush_parser::{Parser, ParserOptions, unquote_str, word};
use clap::error::{ContextKind, ErrorKind};
use clap::{Arg, Command, value_parser};
use clap_markdown::{MarkdownOptions, help_markdown_command_custom};
use pinax_config::registry::{KeysTable, key};
use pinax_fs::store::DiskStore;
use pinax_kernel::manual_table::ManualTable;
use pinax_kernel::store::StoreFiles;
use pinax_lifecycle::manual::{every_field, unsettable_fields};
use pinax_lifecycle::notes::Note;
use pinax_lifecycle::setup::Question;
use pinax_pages::ports::PageUniverse;
use regex::Regex;
use serde_json::{Value, json};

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

fn setup_asks() -> String {
    let asks: Vec<_> = Question::all().map(|asks| format!("* `{asks}`")).collect();
    format!("**Questions:**\n\n{}", asks.join("\n"))
}

fn commands() -> String {
    let options = MarkdownOptions::new().show_footer(false).show_table_of_contents(false);
    let command_line = pinax_cli::command_line().mut_subcommands(|command| {
        if command.get_name() == "setup" { command.after_help(setup_asks()) } else { command }
    });
    let said = help_markdown_command_custom(&command_line, &options);
    let commands = said.lines().skip_while(|line| !line.starts_with("## "));
    commands.map(as_a_line).collect::<Vec<_>>().join("\n")
}

fn reference() {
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
                     force.\n\nAt the top of `local.toml`, before any table, three more may stand, which are of no one store: `store`, where \
                     your store is (`store = \"~/notes\"`; `~/pinax` when it is not there), `fetch_timeout`, how many seconds a fetch from the remote may take (4 when it is not there), and `look_for_updates`, whether a Pinax that is open asks once a day for a newer one (`true` when it is not there). A variable that is set overrides \
                     the first two: `PINAX_DIR` and `PINAX_FETCH_TIMEOUT`.\n\n{}",
                    KeysTable.table().markdown()
                ),
            ),
        ),
    ]);
    println!("{}", serde_json::to_string_pretty(&pages).expect("pages are text"));
}

const OF_NIX: &str = "programs.pinax.";

static TO_FILL_IN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<\w(?:[\w -]*\w)?>").expect("what a reader fills in is a valid regex"));

const FILES: [&str; 3] = [".md", ".toml", ".json"];

fn has_option(command: &Command, option: &str) -> bool {
    let name = option.split('=').next().unwrap_or(option);
    command.get_arguments().any(|arg| arg.get_long().is_some_and(|long| name.strip_prefix("--") == Some(long)))
}

fn anywhere(command: &Command, option: &str) -> bool {
    has_option(command, option) || command.get_subcommands().any(|under| anywhere(under, option))
}

fn taking_any_value(command: Command) -> Command {
    let any = |arg: Arg| if arg.get_action().takes_values() { arg.value_parser(value_parser!(String)) } else { arg };
    command.mut_args(any).mut_subcommands(taking_any_value)
}

fn unknown_in_command(pinax: &Command, words: &[String]) -> Option<String> {
    let typed = iter::once("pinax").chain(words.iter().map(String::as_str));
    let error = pinax.clone().try_get_matches_from(typed.clone()).err()?;
    let named = match error.kind() {
        ErrorKind::UnknownArgument => error.get(ContextKind::InvalidArg),
        ErrorKind::InvalidSubcommand => error.get(ContextKind::InvalidSubcommand),
        _ => return None,
    };
    let named = named.map(ToString::to_string).unwrap_or_default();
    let before = typed.take_while(|word| !word.starts_with(&named));
    Some(before.chain([named.as_str()]).collect::<Vec<_>>().join(" "))
}

fn is_setting(word: &str) -> bool {
    let is_name = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    word.contains('.') && word.split('.').all(is_name) && !FILES.iter().any(|end| word.ends_with(end))
}

fn is_run(read: &Value) -> Option<Vec<String>> {
    let after = read["suffix"].as_array().into_iter().flatten();
    let after = after.filter_map(|said| said.get("Word").or_else(|| said.get("AssignmentWord")?.get(1)));
    let words = iter::once(read.get("word_or_name")?).chain(after);
    Some(words.filter_map(|word| word["value"].as_str()).map(unquote_str).collect())
}

fn every_command(read: &Value) -> Vec<Vec<String>> {
    let within: Vec<&Value> = match read {
        Value::Array(parts) => parts.iter().collect(),
        Value::Object(parts) => parts.values().collect(),
        _ => return Vec::new(),
    };
    let said = |name: &str| read.get(name).and_then(Value::as_str);
    let word = said("value").and_then(|word| word::parse(word, &ParserOptions::default()).ok());
    let mut commands: Vec<_> = is_run(read).into_iter().collect();
    commands.extend(within.into_iter().flat_map(every_command));
    commands.extend(said("CommandSubstitution").into_iter().flat_map(typed));
    commands.extend(word.into_iter().flat_map(|pieces| every_command(&json!(pieces))));
    commands
}

fn typed(line: &str) -> Vec<Vec<String>> {
    match Parser::new(line.as_bytes(), &ParserOptions::default()).parse_program() {
        Ok(program) => every_command(&json!(program)),
        Err(_) => vec![line.split_whitespace().map(str::to_owned).collect()],
    }
}

fn unknown(pinax: &Command, code: &str) -> Option<String> {
    let first = code.split([' ', '=']).next().unwrap_or(code);
    if first.starts_with("--") {
        return (!anywhere(pinax, first)).then(|| first.to_owned());
    }
    if is_setting(first) && !code.starts_with(OF_NIX) {
        return key(first).is_none().then(|| first.to_owned());
    }
    typed(&TO_FILL_IN.replace_all(code, "…")).iter().find_map(|words| {
        let at = words.iter().position(|word| word == "pinax" || word.ends_with("/bin/pinax"))?;
        unknown_in_command(pinax, &words[at + 1..])
    })
}

fn faults(pinax: &Command, path: &str, text: &str) -> Vec<String> {
    let note = match Note::parse(path, text) {
        Ok(Some(note)) => note,
        Ok(None) => return Vec::new(),
        Err(fault) => return vec![fault.to_string()],
    };
    let codes = note.ways().flat_map(|way| way.split('`').skip(1).step_by(2));
    codes.filter_map(|code| unknown(pinax, code)).map(|name| format!("Pinax has no `{name}`")).collect()
}

fn notes(folder: &str) -> ExitCode {
    let mut pinax = taking_any_value(pinax_cli::command_line());
    pinax.build();
    let kept = DiskStore::new(Path::new(folder));
    let mut is_right = true;
    for path in kept.files() {
        let text = match kept.read_text(&path) {
            Ok(text) => text,
            Err(why) => {
                eprintln!("{path}: cannot be read ({why})");
                is_right = false;
                continue;
            }
        };
        for fault in faults(&pinax, path.as_str(), &text) {
            eprintln!("{path}: {fault}");
            is_right = false;
        }
    }
    if is_right { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => {
            reference();
            ExitCode::SUCCESS
        }
        ["--notes", folder] => notes(folder),
        _ => {
            eprintln!("pinax-reference [--notes <folder>]");
            ExitCode::from(2)
        }
    }
}
