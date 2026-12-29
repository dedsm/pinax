use crate::workload::{build_clean_store, page};
use crate::{Client, Sandbox, Serving, meeting_with, series_page};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const CREATED: &str = "2026-12-01";

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

pub fn goal(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "goal", "active", CREATED, fields)
}

pub fn project(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "project", "active", CREATED, fields)
}

pub fn area(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "area", "active", CREATED, fields)
}

#[track_caller]
pub fn at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

pub fn resource(title: &str, status: &str, tag: &str, fields: &[(&str, &str)]) -> String {
    let tags = format!("[{tag}]");
    let fields: Vec<(&str, &str)> =
        fields.iter().copied().chain((!tag.is_empty()).then_some(("tags", tags.as_str()))).collect();
    page(title, "resource", status, CREATED, &fields)
}

pub fn meets(s: &Sandbox, sid: &str, date: &str, status: &str, topics: &[&str]) {
    s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, status, topics, &[]));
}

pub fn meet(s: &Sandbox) {
    for (slug, name, summary) in [
        ("bo", "Bo Dahl", "Crane crew"),
        ("ines", "Ines Carvalho", "Head of operations"),
        ("noor", "noor Haddad", ""),
        ("ravi", "Ravi Menon", "Port integrations"),
        ("dag", "Dag Vik", "Finance"),
        ("zoe", "Zoe Ames", "Customs"),
        ("alma", "alma Aalto", "Harbour office"),
        ("cy", "Cy Holm", ""),
    ] {
        s.write(&format!("resources/{slug}.md"), &resource(name, "active", "person", &[("summary", summary)]));
    }
    s.write("resources/left.md", &resource("Gone Person", "archived", "person", &[]));
    s.write("resources/n-aaaaaa.md", &series_page("1:1 with Bo Dahl", &["bo"], ""));
    s.write("resources/n-bbbbbb.md", &series_page("harbour weekly", &["ines", "noor"], "").replace("1w", "2w"));
    s.write("resources/n-cccccc.md", &series_page("Closed today", &["ravi"], "").replace("1w", "3m"));
    s.write("resources/n-dddddd.md", &series_page("Late ones", &["dag"], "").replace("cadence: 1w\n", ""));
    s.write("resources/n-eeeeee.md", &series_page("Ended", &["cy"], "").replace("status: active", "status: archived"));
    meets(
        s,
        "n-aaaaaa",
        "2026-12-08",
        "planned",
        &["Rota", "↩ 2026-12-01#abc123 — Budget", "~~Dropped~~", "Talked through"],
    );
    meets(s, "n-aaaaaa", "2026-12-31", "planned", &["Only one"]);
    meets(s, "n-aaaaaa", "2027-01-05", "planned", &[]);
    meets(s, "n-bbbbbb", "2026-12-09", "planned", &[]);
    meets(s, "n-cccccc", "2026-12-09", "done", &["Was said"]);
    meets(s, "n-cccccc", "2026-12-16", "archived", &["Called off"]);
    meets(s, "n-dddddd", "2026-12-01", "planned", &["All said"]);
    for (path, topic) in [
        ("resources/n-aaaaaa/2026-12-08-n-aaaaaa.md", "- [ ] Talked through"),
        ("resources/n-dddddd/2026-12-01-n-dddddd.md", "- [ ] All said"),
    ] {
        s.write(path, &s.read(path).replace(topic, &topic.replace("[ ]", "[x]")));
    }
    meets(s, "n-eeeeee", "2026-12-20", "planned", &[]);
}

pub fn every_list() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("every list", build_every_list);
    s
}

pub fn build_every_list(s: &Sandbox) {
    build_clean_store(s);
    s.write("projects/quiet.md", &page("Old handbook", "project", "active", "2026-11-01", &[]));
    s.write("projects/held.md", &page("Berth feed", "project", "blocked", "2026-11-01", &[]));
    s.write("projects/slow.md", &page("Slow burner", "project", "active", "2026-11-01", &[("quiet_days", "50")]));
    s.write("projects/aging.md", &page("Aging dues", "project", "active", "2026-11-01", &[("due", "2027-02-01")]));
    s.commit_on("2026-11-01", "quiet");
    s.write("areas/house.md", &area("House", &[("summary", "The house through the year")]));
    s.write("areas/writing.md", &area("Writing", &[]));
    s.write(
        "projects/focus.md",
        &project("Route planner", &[("attention", "focus"), ("next", "decide the solver"), ("due", "2026-12-20")]),
    );
    s.write(
        "projects/late.md",
        &project("Customs pilot", &[("due", "2026-12-04"), ("next", "get it signed"), ("parent", "[[house]]")]),
    );
    s.write("projects/later.md", &project("Windows", &[("due", "2027-01-08"), ("parent", "[[house]]")]));
    s.write("projects/soon.md", &project("Yard", &[("due", "2026-12-30")]));
    s.write("projects/stuck.md", &page("Stuck focus", "project", "blocked", CREATED, &[("attention", "focus")]));
    s.write("projects/wanted.md", &page("Wanted focus", "project", "planned", CREATED, &[("attention", "focus")]));
    s.write("projects/deep.md", &project("Deep one", &[("parent", "[[delays]]")]));
    s.write("projects/gone.md", &page("Gone initiative", "initiative", "done", CREATED, &[("parent", "[[house]]")]));
    s.write("projects/under.md", &page("Under the gone", "project", "planned", CREATED, &[("parent", "[[gone]]")]));
    s.write("projects/maybe.md", &page("Tide essay", "project", "idea", CREATED, &[("parent", "[[writing]]")]));
    s.write("projects/plan.md", &page("Night rota", "initiative", "planned", CREATED, &[]));
    s.write("projects/done.md", &page("Finished one", "project", "done", CREATED, &[("parent", "[[house]]")]));
    s.write(
        "goals/delays.md",
        &(goal("Cut delays", &[("due", "2026-12-28"), ("parent", "[[house]]"), ("summary", "Faster ports")])
            + "\n## Milestones\n\n- [x] 2026-12-01 — one port\n- [ ] 2027-01-15 — every port\n- [ ] 2026-12-20 — a full week\n"),
    );
    s.write("goals/nights.md", &goal("Quiet nights", &[("horizon", "half"), ("summary", "Sleep through")]));
    s.write("goals/zeta.md", &goal("Zeta late", &[("horizon", "quarter"), ("due", "2026-12-05")]));
    s.write("goals/alpha.md", &goal("Alpha aim", &[("horizon", "quarter")]));
    s.write("goals/warm.md", &goal("A warm house", &[("horizon", "year"), ("due", "2027-11-30")]));
    meet(s);
    s.write("resources/tides.md", &resource("Tides", "active", "", &[("summary", "Twice a day")]));
    s.write("resources/vik.md", &resource("Vik", "active", "org", &[]));
    s.commit_on("2026-12-08", "the rest");
}
