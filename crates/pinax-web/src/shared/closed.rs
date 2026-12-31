use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A screen that cannot show its page: what is so and what to do, then what follows, said only while what it needs
/// holds. What stands between backquotes is a path or a command, between as many of them as CommonMark asks of a code span.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Closed {
    pub title: String,
    pub says: String,
    pub then: String,
    pub needs: Needs,
    pub opens: Option<Opening>,
}

/// What opens a locked store from the page that says it is locked: its place, whether it was just brought here, and each way
/// there is, its password, the GPG key that is here and whose it is, or a file of its key; and whether this is a Mac.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Opening {
    pub place: String,
    pub is_just_brought: bool,
    pub password: bool,
    pub gpg: Option<String>,
    pub file: bool,
    pub is_mac: bool,
}

/// What a sentence takes for granted: that the run goes on, or that it follows the store too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Needs {
    Run,
    Following,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shut {
    Locked(Closed),
    Unlocking(Closed),
    Absent(Closed),
    Unreadable(Closed),
}

impl Shut {
    pub fn in_a_line(&self) -> String {
        let (Shut::Locked(shut) | Shut::Unlocking(shut) | Shut::Absent(shut) | Shut::Unreadable(shut)) = self;
        format!("{}. {}", shut.title, shut.says)
    }

    pub fn unlocking() -> Shut {
        Shut::Unlocking(Closed { needs: Needs::Run, ..unlockable(LOCKED, "Another command is unlocking it.") })
    }

    pub fn still_unlocking() -> Shut {
        Shut::Locked(reloaded(LOCKED, "Another command has not finished unlocking it. Let it finish."))
    }

    pub fn locked(typed: &[&str]) -> Shut {
        Shut::Locked(unlockable(LOCKED, &to_type(typed)))
    }

    pub fn opened_by(self, opens: Option<Opening>) -> Shut {
        match self {
            Shut::Locked(closed) => Shut::Locked(Closed { opens, ..closed }),
            shut => shut,
        }
    }

    pub fn page_locked(typed: &[&str]) -> Shut {
        Shut::Locked(unlockable("This page is still locked", &to_type(typed)))
    }

    pub fn untold(why: &str, remedy: &str) -> Shut {
        let says = format!("{}. To put it right: {remedy}.", capitalised(why));
        Shut::Locked(reloaded("Pinax cannot tell whether your store is locked", &says))
    }

    pub fn absent(store: &str, makes: &str, brings: &str) -> Shut {
        let says = format!(
            "Pinax looked for it at {}. Run {} to make one, or {} to bring one here.",
            code(store),
            code(makes),
            code(brings)
        );
        Shut::Absent(reloaded("There is no store here", &says))
    }

    pub fn not_text(path: &str) -> Shut {
        let says = format!(
            "{} is not saved as UTF\u{2011}8 text. Open it in an editor and save it with the encoding UTF\u{2011}8.",
            code(path)
        );
        Shut::Unreadable(reloaded(UNREADABLE, &says))
    }

    pub fn unreadable(path: &str, why: &str) -> Shut {
        let says = format!("This computer does not let Pinax open {} ({why}). Check the file.", code(path));
        Shut::Unreadable(reloaded(UNREADABLE, &says))
    }

    pub fn task_unread(why: &str) -> Shut {
        Shut::Unreadable(reloaded("This task cannot be read", why))
    }
}

const LOCKED: &str = "Your store is locked";

const UNREADABLE: &str = "This page cannot be read";

fn unlockable(title: &str, says: &str) -> Closed {
    let then = "This page opens by itself once it is unlocked.".to_owned();
    Closed { title: title.to_owned(), says: says.to_owned(), then, needs: Needs::Following, opens: None }
}

fn reloaded(title: &str, says: &str) -> Closed {
    let then = "Then reload this page.".to_owned();
    Closed { title: title.to_owned(), says: says.to_owned(), then, needs: Needs::Run, opens: None }
}

fn code(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let (fence, pad) = ("`".repeat(longest + 1), if longest > 0 { " " } else { "" });
    format!("{fence}{pad}{text}{pad}{fence}")
}

fn to_type(commands: &[&str]) -> String {
    let commands: Vec<String> = commands.iter().map(|command| format!("`{command}`")).collect();
    format!("Run {} in a terminal.", commands.join(", then "))
}

fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_the_bound_of_an_unlock_the_store_is_locked_and_nothing_opens_by_itself() {
        let Shut::Locked(Closed { title, says, then, needs, .. }) = Shut::still_unlocking() else {
            panic!("a locked store")
        };
        assert_eq!(title, "Your store is locked");
        assert_eq!(says, "Another command has not finished unlocking it. Let it finish.");
        assert_eq!((then.as_str(), needs), ("Then reload this page.", Needs::Run));
    }

    #[test]
    fn a_path_is_told_apart_from_the_words_whatever_backquotes_it_holds() {
        assert_eq!(code("projects/a.md"), "`projects/a.md`");
        assert_eq!(code("a`b``.md"), "``` a`b``.md ```");
    }
}
