use pinax_spec::{checkout, dated_by_a_version_before_23};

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
fn ac119a_the_skill_tells_of_no_adoption_and_of_no_store_before_23() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let text = skill.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let rest = text.replace("second brain", "").replace("my brain", "");
    assert!(!rest.contains("brain"), "the skill names brain:\n{rest}");
    assert!(!rest.contains("adopts"), "the skill tells of an adoption:\n{rest}");
    assert_eq!(dated_by_a_version_before_23(&skill), Vec::<String>::new(), "the skill dates a rule by an old version");
    assert!(rest.contains("a store below v23"), "the skill says what sync refuses:\n{rest}");
}

#[test]
fn ac94a_description_names_my_brain_and_second_brain_with_examples() {
    let text = description();
    for words in ["\"second brain\"", "\"my brain\"", "\"store this in my brain\"", "\"what's in my brain about X\""] {
        assert!(text.contains(words), "the skill's description holds {words}: {text}");
    }
}
