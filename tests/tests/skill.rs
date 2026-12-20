//! The skill the Home Manager module installs: the words in its description that choose it.

use pinax_spec::checkout;

/// The frontmatter's `description`, its first line's text and the indented lines that continue it, joined by single
/// spaces as YAML folds them, whatever the scalar's style.
fn description() -> String {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let front = skill
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(front, _)| front)
        .expect("SKILL.md opens with a frontmatter block");
    let mut lines = front.lines().skip_while(|l| !l.starts_with("description:"));
    let head = lines.next().expect("the frontmatter has a description");
    let first = head["description:".len()..].trim();
    std::iter::once(first).chain(lines.take_while(|l| l.starts_with(' ')).map(str::trim)).collect::<Vec<_>>().join(" ")
}

#[test]
fn ac94a_description_names_my_brain_and_second_brain_with_examples() {
    let text = description();
    for words in ["\"second brain\"", "\"my brain\"", "\"store this in my brain\"", "\"what's in my brain about X\""] {
        assert!(text.contains(words), "the skill's description holds {words}: {text}");
    }
}
