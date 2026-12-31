use pinax_spec::page_read::{LOGGED, PARTED, named, near, rows_of, section, sections, store, told, under_it};
use pinax_spec::words;
use pinax_spec::workload::{page, project};
use serde_json::Value;

fn decisions(of: &[Value]) -> Vec<(bool, String)> {
    let told = |piece: &Value| {
        let held = rows_of(&piece["holds"]);
        let day = piece["at"]["said"].as_str().map(str::to_owned);
        let title = words(&held[0]).into_iter().chain(day).chain(held[1..].iter().flat_map(words));
        (piece["struck"] == true, title.collect::<Vec<_>>().join(" "))
    };
    of.iter().map(told).collect()
}

#[test]
fn ac138d_ac138e_what_is_not_the_usual_in_decisions_steps_fields_and_the_log_is_kept_by_the_server() {
    let s = store();
    let body = "\n## Decisions\n\n### Go by land — 2026-11-01\n\n### Go by air — 2026-13-01\n\nIt has no such month.\n\n\
                ### ~~Row~~ Sail — 2026-12-02\n\n### ~~Swim~~ — 2026-12-05\n";
    s.write("projects/odd.md", &(project("Route planner", &[]) + body));
    let none = project("Not told", &[("verified", "2026-12-02")]) + "\n## Current state\n\n## Why\n\nSo.\n";
    s.write("projects/none.md", &none);
    let parted = page("Route", "goal", "active", "2026-12-01", &[("parent", "[[sail]]"), ("due", "soon")]) + PARTED;
    s.write("goals/parted.md", &parted);
    s.write("goals/sail.md", &page("Sail", "goal", "active", "2026-12-01", &[]));
    s.write("projects/bare.md", "Only words.\n");
    s.write("projects/other.md", &(project("Other", &[]) + "\nIt waits for [[bare]].\n"));
    s.write("log.md", LOGGED);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);

    let odd = decisions(&section(&app.sheet("projects/odd.md")["body"], "Decisions"));
    let order = [
        (false, "Row Sail 2 December"),
        (false, "Go by air — 2026-13-01"),
        (false, "It has no such month."),
        (false, "Go by land 1 November"),
        (true, "Swim 5 December"),
    ];
    assert_eq!(odd, order.map(|(struck, told)| (struck, told.to_owned())));
    let none = app.sheet("projects/none.md");
    assert_eq!(sections(&none["body"]), ["Why", "Milestones"]);
    assert!(!none.to_string().contains("Checked"), "{none}");
    assert!(named(&none["details"]).contains(&["Last checked".to_owned(), "2 December".to_owned()]));
    let sail = app.sheet("goals/sail.md");
    assert_eq!(
        under_it(&sail["work"], "rows"),
        [["Route", "1 of 3 milestones reached. Next: nested"]],
        "the same count"
    );
    let bare = app.sheet("projects/bare.md");
    assert_eq!(told(&bare["history"]), ["3 December begun with Other"]);
    assert_eq!(near(&bare["mentions"]), [["Other", "It waits for bare."]]);
}
