use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Sandbox, fm, meeting_with, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const PICKS: &str = "Pick";

const REASONS: [&str; 8] =
    ["overdue", "owed alert", "due lead", "meeting today", "focus", "owed", "due soon", "quiet"];

const FLAGS: [&str; 16] = [
    "overdue",
    "due today",
    "in lead",
    "in window",
    "owed alert",
    "over threshold",
    "stalled",
    "orphaned",
    "blocked",
    "focus",
    "tracking",
    "over limit",
    "carried",
    "planned past",
    "sensitive",
    "unscheduled",
];

fn busy() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 3\n[day]\npick_max = 12\n[limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[tasks]\n\
         owed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05"), ("next", "call the bank")]));
    s.write("projects/o2.md", &project("<b>Bold</b> & <img src=x onerror=alert(1)>", &[("due", "2026-12-06")]));
    s.write("projects/f1.md", &project("Write the talk", &[("attention", "focus"), ("next", "the outline")]));
    s.write("projects/l1.md", &project("Book the train", &[("due", "2026-12-11")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-20")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-09-01", &[]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/t1.md", &project("Watch the market", &[("attention", "tracking")]));
    let task = |uuid: &str, summary: &str, tag: &str| {
        let mut task = task(uuid, 1, &[tag, "pat-doe"], "");
        task["summary"] = json!(summary);
        task
    };
    s.tasks(&json!([
        task("11111111-1111-4111-8111-111111111111", "Send Pat the notes", "they-wait"),
        task("22222222-2222-4222-8222-222222222222", "Get the keys back", "i-wait"),
    ]));
    s.series("n-abc123", "Pat / me", &["pat-doe"]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    s
}

fn quiet() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn words(name: &Value) -> String {
    name.as_str().expect("a name").replace('_', " ")
}

fn segments(leaves: &[String]) -> Vec<String> {
    leaves.iter().flat_map(|leaf| leaf.split(" · ")).map(|text| text.trim().to_owned()).collect()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

#[test]
fn ac120b_the_picks_are_the_day_s_in_its_order_with_its_reasons_and_flags() {
    let s = busy();
    let doc = s.day(&[]);
    let picks = list(&doc["pick"]);
    let reasons: Vec<String> = picks.iter().map(|p| words(&p["reason"])).collect();
    for reason in ["overdue", "owed alert", "due lead", "meeting today", "focus", "due soon", "quiet"] {
        assert!(reasons.iter().any(|r| r == reason), "the store has no {reason} pick: {reasons:?}");
    }
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    let shown = client.items(PICKS);
    assert_eq!(shown.len(), picks.len(), "{shown:?}");
    let text = s.pinax(&["day"]).ok().stdout;
    let lines: Vec<&str> = text.lines().skip_while(|l| *l != "Pick").skip(1).take(picks.len()).collect();
    for ((leaves, pick), line) in shown.iter().zip(picks).zip(lines) {
        let (reason, rank) = (words(&pick["reason"]), pick["rank"].to_string());
        let line = line.trim_start().strip_prefix(&format!("{rank}. ")).expect("the pick's rank");
        let line = line.strip_prefix(&reason).expect("the pick's reason");
        let named = |text: &String| REASONS.contains(&text.as_str()) || FLAGS.contains(&text.as_str());
        let said = line.split(" · ").flat_map(|part| part.split(" → ")).map(|part| part.trim().to_owned());
        let mut expected: Vec<String> = said.filter(|part| !named(part)).collect();
        expected.push(reason);
        expected.extend(list(&pick["item"]["flags"]).iter().map(words));
        let mut told: Vec<String> = segments(leaves)
            .into_iter()
            .map(|part| part.trim_start_matches('→').trim().to_owned())
            .filter(|part| !part.is_empty() && part.trim_end_matches('.') != rank)
            .collect();
        expected.sort();
        told.sort();
        assert_eq!(told, expected, "the day's text says {line:?}, the page {leaves:?}");
        assert!(line.contains(pick["item"]["title"].as_str().expect("a title")), "{line}");
    }
    assert_eq!(client.eval("document.querySelectorAll('img[src=x]').length"), 0);
}

#[test]
fn ac120b_the_counts_are_the_day_s_as_its_text_words_them() {
    let s = busy();
    s.write(
        "pinax.toml",
        "[day]\npick_max = 2\n[limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[tasks]\nowed_tag = \"they-wait\"\n\
         waiting_tag = \"i-wait\"\n",
    );
    let text = s.pinax(&["day"]).ok().stdout;
    let lines: Vec<&str> = text.lines().filter(|l| l.contains(" · ") && !l.starts_with("  ")).collect();
    assert!(lines.iter().any(|l| l.starts_with("+ ") && l.contains(" more ") && l.contains(" waiting (")), "{text}");
    assert!(lines.iter().any(|l| l.contains("active 6/3 ⚠")), "{text}");
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    let shown = segments(&client.leaves());
    let of_the_head = |l: &&&str| !l.starts_with("pinax day");
    for segment in lines.iter().filter(of_the_head).flat_map(|l| l.trim_start_matches("+ ").split(" · ")) {
        assert!(shown.iter().any(|s| s.trim_start_matches("+ ") == segment), "expected {segment:?} in {shown:?}");
    }
    let doc = s.day(&[]);
    assert!(shown.iter().any(|s| s.contains(doc["date"].as_str().expect("a date"))), "{shown:?}");
}

#[test]
fn ac120b_a_day_with_nothing_to_pick_says_so_and_each_load_reads_the_store_again() {
    let s = quiet();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("nothing to pick");
    assert_eq!(client.items(PICKS), Vec::<Vec<String>>::new());
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    client.reload();
    client.shows("Renew the lease");
}

const BACKDROP: &str = "(() => {
    let at = document.querySelector('li');
    while (at && /^(transparent|rgba\\(.*, 0\\))$/.test(getComputedStyle(at).backgroundColor)) at = at.parentElement;
    const [red, green, blue] = getComputedStyle(at ?? document.body).backgroundColor.match(/[\\d.]+/g).map(Number);
    return (red + green + blue) / 3;
})()";

#[track_caller]
fn accessible(client: &mut Client, scheme: &str) {
    let audit = client.audit();
    assert_eq!((&audit["violations"], &audit["incomplete"]), (&json!([]), &json!([])), "in {scheme}");
    let passed: Vec<&Value> = list(&audit["passes"]).iter().map(|rule| &rule["id"]).collect();
    for rule in ["color-contrast", "document-title", "html-has-lang"] {
        assert!(passed.contains(&&json!(rule)), "{rule} judged nothing in {scheme}: {passed:?}");
    }
}

#[test]
fn ac120e_the_day_reads_in_light_and_dark_with_no_accessibility_violation() {
    let s = busy();
    let picks = list(&s.day(&[])["pick"]).len();
    let mut backdrops = Vec::new();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        let mut client = s.client();
        client.open_as(web.address(), scheme, (1280, 800));
        client.shows("Renew the lease");
        let shown = client.items(PICKS);
        assert_eq!(shown.len(), picks);
        let reasoned = |item: &Vec<String>| segments(item).iter().any(|leaf| REASONS.contains(&leaf.as_str()));
        assert!(shown.iter().all(reasoned), "{shown:?}");
        accessible(&mut client, scheme);
        assert_eq!(client.complaints(), Vec::<String>::new());
        backdrops.push(client.eval(BACKDROP).as_f64().expect("a colour"));
    }
    assert!(backdrops[0] > 200.0 && backdrops[1] < 60.0, "light, then dark: {backdrops:?}");
}

const ENDS_IN_VIEW: &str = "new Promise((done) => {
    const last = [...document.querySelectorAll('li')].at(-1);
    let frames = 0;
    const look = () => {
        const reached = last.getBoundingClientRect().bottom <= innerHeight;
        if (reached || ++frames > 120) done(reached);
        else requestAnimationFrame(look);
    };
    look();
})";

const CONTROLS: &str = "[...document.querySelectorAll('a, button, input, select, textarea, summary, [role=button], [role=link], \
                        [tabindex]')].filter((at) => at.checkVisibility() && at.tabIndex >= 0).length";

const CLICKABLE_BUT_UNREACHABLE: &str = "[...document.querySelectorAll('body *')].filter((at) => \
                                         getComputedStyle(at).cursor === 'pointer' && \
                                         !at.closest('a, button, input, select, textarea, summary, label, [tabindex=\"0\"]')\
                                         ).map((at) => at.outerHTML)";

const FOCUSED: &str = "(() => {
    const seen = (globalThis.reached ??= new Set());
    if (document.activeElement && document.activeElement !== document.body) seen.add(document.activeElement);
    return seen.size;
})()";

#[test]
fn ac120e_the_whole_day_is_reached_by_keyboard_alone() {
    let s = busy();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1024, 260));
    client.shows("Renew the lease");
    assert_eq!(client.eval(ENDS_IN_VIEW), false, "the day is taller than the window");
    client.press("End");
    assert_eq!(client.eval(ENDS_IN_VIEW), true, "the End key brings the last pick into view");
    assert_eq!(client.eval(CLICKABLE_BUT_UNREACHABLE), json!([]));
    let controls = client.eval(CONTROLS).as_u64().expect("a count");
    for _ in 0..controls {
        client.press("Tab");
        client.eval(FOCUSED);
    }
    assert_eq!(client.eval(FOCUSED), json!(controls), "Tab reaches each control");
}
