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

#[test]
fn ac162h_the_skill_makes_every_commit_with_pinax_commit_and_leaves_a_page_changed_twice_to_a_person() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let text = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in ["revert --no-commit <sha>`, then `pinax commit", "rebase --abort", "leave it to a person", "never `git commit`"]
    {
        assert!(text.contains(words), "the skill says {words:?}");
    }
    for never in ["Two machines", "two machines changed", "post-commit", "rebase --continue"] {
        assert!(!text.contains(never), "the skill must not say {never:?}");
    }
}

#[test]
fn ac156k_the_skill_says_where_tasks_are_and_runs_no_other_program_for_them() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let text = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in ["encrypted, on a branch of their own", "`pinax task` alone changes them", "`pinax task import <folder>`"] {
        assert!(text.contains(words), "the skill says {words:?}");
    }
    for never in ["DSTASK_GIT_REPO", "~/.dstask", "`dstask "] {
        assert!(!text.contains(never), "the skill must not say {never:?}");
    }
}

#[test]
fn ac131f_the_skill_names_the_old_program_only_where_its_tasks_are_brought_in() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let lines: Vec<&str> = skill.lines().filter(|line| line.to_lowercase().contains("dstask")).collect();
    assert!(!lines.is_empty() && lines.iter().all(|line| line.contains("pinax task import")), "{lines:?}");
    assert!(skill.contains("`task:<id>`"), "the reference a page holds");
}
