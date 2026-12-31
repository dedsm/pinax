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
    for words in [
        "revert --no-commit <sha>`, then `pinax commit",
        "rebase --abort",
        "leave it to a person",
        "never `git commit`",
    ] {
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
    for words in ["store under `tasks/`, encrypted", "only `pinax task` and the app change them"] {
        assert!(text.contains(words), "the skill says {words:?}");
    }
}

#[test]
fn ac182a_neither_the_skill_nor_the_readme_names_the_old_program_or_an_import_of_its_tasks() {
    for file in ["skills/pinax/SKILL.md", "README.md"] {
        let text = std::fs::read_to_string(checkout().join(file)).expect("the document reads").to_lowercase();
        assert!(!text.contains("dstask") && !text.contains("task import"), "{file}");
    }
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    assert!(skill.contains("`task:<id>`"), "the reference a page holds");
}

#[test]
fn ac182b_the_skill_says_that_a_sync_is_one_commit_and_of_no_field_to_rename() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let text = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains("as one mechanical commit"), "what a sync commits");
    for never in ["has a new name", "have a new name", "person pages first", "person pages had one"] {
        assert!(!text.contains(never), "the skill says {never:?}");
    }
}

#[test]
fn ac184n_the_skill_says_that_a_task_s_notes_are_on_its_screen_and_what_never_goes_in_one() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let text = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in [
        "`pinax task show <id>` and its screen in the app alone show",
        "belongs in evidence",
        "neither in its text nor in its notes",
    ] {
        assert!(text.contains(words), "the skill says {words:?}");
    }
    assert!(!text.contains("alone prints"), "its screen shows them too");
}

#[test]
fn ac195i_the_skill_and_the_manual_say_how_pinax_is_brought_up_to_date_with_nix_and_without() {
    let read = |file: &str| std::fs::read_to_string(checkout().join(file)).expect("the document reads");
    let templates = "crates/pinax-lifecycle/templates";
    for file in ["skills/pinax/SKILL.md", &format!("{templates}/.agents/rules/maintaining.md")] {
        let text = read(file);
        let line = "releases/latest/download/pinax-cli-installer.sh | sh";
        for words in ["rebuild", line, "`pinax setup`", "`pinax hooks --install`"] {
            assert!(text.contains(words), "{file} says {words:?}");
        }
    }
    for file in ["AGENTS.md", ".agents/rules/tooling.md", ".agents/rules/encryption.md"] {
        let text = read(&format!("{templates}/{file}"));
        assert!(
            !text.contains("(the rebuild") && !text.contains("rebuild it to"),
            "{file}: not every machine is rebuilt"
        );
    }
    let skill = read("skills/pinax/SKILL.md");
    assert!(!skill.contains("Nix-managed") && !skill.contains("read-only Nix"), "not every pinax is Nix's");
}

#[test]
fn ac257d_the_skill_and_the_manual_have_an_agent_ask_in_the_chat_and_give_setup_the_answers() {
    for file in ["skills/pinax/SKILL.md", "crates/pinax-lifecycle/templates/.agents/rules/maintaining.md"] {
        let text = std::fs::read_to_string(checkout().join(file)).expect("the document reads");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let (_, setup) =
            text.split_once("then `pinax setup").expect("how what connects the agents is brought up to date");
        let setup = setup.split_once("`pinax hooks --install` (").expect("what comes after it").0;
        for words in ["ask in the chat", "`--yes`", "`--no-reminders`", "`--app`", "125 MB"] {
            assert!(setup.contains(words), "{file} says {words:?}: {setup}");
        }
        assert!(!setup.contains("terminal"), "{file} sends nobody to one: {setup}");
    }
}

#[test]
fn ac206e_the_skill_s_step_for_a_commit_names_the_two_flags_and_when_each_fits() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let step = skill.split("\n4. **Commit**").nth(1).and_then(|rest| rest.split("\n## ").next()).expect("its step");
    let text = step.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in ["`--checked`", "`--same-facts`", "`pinax find --changed <page>", "mend"] {
        assert!(text.contains(words), "the step says {words:?}: {text}");
    }
}

fn skill() -> String {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    skill.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn ac207k_the_skill_names_the_form_that_lists_the_live_projects_and_the_flag_of_a_commit_replayed() {
    let text = skill();
    assert!(text.contains("a harness without the hook runs `pinax where --hook` itself once"), "{text}");
    let replayed = text.split("`git cherry-pick --no-commit`, then ").nth(1).expect("how a change is replayed");
    assert!(replayed.starts_with("`pinax commit --checked"), "{}", &replayed[..80]);
}

#[test]
fn ac211e_the_skill_says_of_a_search_what_the_manual_says() {
    let text = skill();
    let query = text.split("- **Query**").nth(1).and_then(|rest| rest.split("- **Update status**").next());
    let query = query.expect("its part");
    for words in [
        "anything about a subject starts with `pinax find`",
        "two or three wordings",
        "each fact that would change what the person does",
        "no owner, no decision, no answer",
        "what is being done about it, and the date",
        "where pages disagree, give both",
        "name a page you passed over that may matter",
    ] {
        assert!(query.contains(words), "it says {words:?}: {query}");
    }
}

#[test]
fn ac272f_the_skill_says_what_is_opened_of_a_search_and_what_grep_is_for_as_the_manual_does() {
    let text = skill();
    let query = text.split("- **Query**").nth(1).and_then(|rest| rest.split("- **Update status**").next());
    let query = query.expect("its part");
    for words in [
        "several subjects are a search each, with `--limit 5`",
        "put the pages of all the searches together",
        "open whole each that could matter, once",
        "`Sources`",
        "`grep` is for a line inside a page that was found",
        "each place of a phrase that is about to change",
    ] {
        assert!(query.contains(words), "it says {words:?}: {query}");
    }
    assert!(!query.contains("the first ten") && !query.contains("the first five"), "no number of pages: {query}");
}

#[test]
fn ac212e_the_skill_names_a_round_with_a_subject_and_without_beside_the_sync_and_its_rule_file() {
    assert!(description().contains("`--consolidate`"), "{}", description());
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let parts: Vec<&str> = skill.split("\n## ").collect();
    let at = parts.iter().position(|part| part.starts_with("Consolidate (`/pinax --consolidate [<subject>]`)\n"));
    let at = at.expect("the part for a round");
    let beside = [at.checked_sub(1), at.checked_add(1)].into_iter().flatten().filter_map(|at| parts.get(at));
    assert!(beside.into_iter().any(|part| part.starts_with("Sync (`/pinax --sync`)\n")), "beside the sync");
    let round = parts[at].split_whitespace().collect::<Vec<_>>().join(" ");
    for words in
        ["`<store>/.agents/rules/consolidate.md`", "`--consolidate <subject>`", "`--consolidate` alone", "whole store"]
    {
        assert!(round.contains(words), "it says {words:?}: {round}");
    }
}

#[test]
fn ac212d_the_skill_says_that_asking_for_a_round_is_the_approval_where_it_says_what_is_proposed_first() {
    let text = skill();
    let proposed = text.split("resolving a contradiction is").nth(1).expect("what is proposed first");
    let proposed = proposed.split(" - ").next().expect("its line");
    assert!(proposed.contains("you propose") && proposed.contains("asking for a round"), "{proposed}");
    assert!(proposed.contains("is that approval") && proposed.contains("`--consolidate`"), "{proposed}");
}

#[test]
fn ac212a_the_skill_holds_no_second_way_to_put_pages_in_order_and_its_lint_leads_to_the_round() {
    let text = skill();
    for moved in ["work the ladder", "hub + children", "pre-split commit", "by line range", "flag contradictions"] {
        assert!(!text.contains(moved), "the round's own file says {moved:?}");
    }
    let lint = text.split("- **Lint").nth(1).and_then(|rest| rest.split("- **People**").next()).expect("the lint");
    assert!(lint.contains("propose one (Consolidate, below)"), "{lint}");
}

#[test]
fn ac220l_the_skill_sends_who_asks_to_prepare_a_meeting_to_the_rules_on_meetings() {
    let skill = std::fs::read_to_string(checkout().join("skills/pinax/SKILL.md")).expect("skills/pinax/SKILL.md reads");
    let text = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(description().contains("prepare a meeting"), "it is taken up when that is asked: {}", description());
    let (_, after) = text.split_once("Asked to prepare a meeting").expect("what it does then");
    let told: String = after.chars().take(300).collect();
    assert!(
        told.contains("`.agents/rules/meetings-and-reviews.md`") && told.contains("\"Prepare a meeting\""),
        "{told}"
    );
}

#[test]
fn ac227e_a_sync_has_the_owner_s_files_read_against_the_new_manual_before_the_report() {
    let text = skill();
    let sync = text.split("## Sync (`/pinax --sync`)").nth(1).and_then(|rest| rest.split(" ## ").next());
    let sync = sync.expect("the skill's sync");
    let at = |words: &str| sync.find(words).unwrap_or_else(|| panic!("the sync says {words:?}: {sync}"));
    assert!(at("then **`pinax sync`**") < at("check against the new manual"), "after the sync");
    assert!(at("check against the new manual") < at("then report a summary"), "before the report");
    let maintaining = checkout().join("crates/pinax-lifecycle/templates/.agents/rules/maintaining.md");
    let maintaining = std::fs::read_to_string(maintaining).expect("maintaining.md reads");
    let maintaining = maintaining.split_whitespace().collect::<Vec<_>>().join(" ");
    for (which, text) in [("the skill", sync), ("maintaining.md", &maintaining)] {
        for words in ["skip, replace or go around", "asks for more", "file and line", "before the owner agrees"] {
            assert!(text.contains(words), "{which} says {words:?}: {text}");
        }
    }
}

#[test]
fn ac228f_a_sync_has_the_person_told_what_is_new_and_offered_to_set_up_what_needs_it() {
    let text = skill();
    let sync = text.split("## Sync (`/pinax --sync`)").nth(1).and_then(|rest| rest.split(" ## ").next());
    let sync = sync.expect("the skill's sync");
    let at = |words: &str| sync.find(words).unwrap_or_else(|| panic!("the sync says {words:?}: {sync}"));
    assert!(at("then **`pinax sync`**") < at("New in Pinax since the last sync:"), "after the sync");
    let (_, told) = sync.split_once("New in Pinax since the last sync:").expect("what is new");
    for words in ["in your own report", "offer to set up", "only on their word", "Nix configuration", "show the line"] {
        assert!(told.contains(words), "the skill says {words:?}: {told}");
    }
    let how = std::fs::read_to_string(checkout().join("changelog.d/README.md")).expect("how a note is written");
    let how = how.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in ["Get it: ", "Try it: ", "Get it with Nix: ", "Get it without Nix: ", "typed, pressed or set", "page"]
    {
        assert!(how.contains(words), "changelog.d/README.md says {words:?}: {how}");
    }
}

#[test]
fn ac275f_a_sync_has_the_person_asked_whether_agents_write_reports_and_their_answer_kept() {
    let text = skill();
    let sync = text.split("## Sync (`/pinax --sync`)").nth(1).and_then(|rest| rest.split(" ## ").next());
    let sync = sync.expect("the skill's sync");
    for words in ["should agents write down what goes wrong with Pinax?", "`pinax report --on`", "`pinax report --off`"]
    {
        assert!(sync.contains(words), "the skill says {words:?}: {sync}");
    }
    assert!(sync.contains("never answer it yourself"), "{sync}");
}
