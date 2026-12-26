use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;

use pinax_spec::reading::{blocks, shows_a_block};
use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Heard, Sandbox, Serving, broken, undecided};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const JUST_CHANGED: &str = "Changed just now";

const JUST_REMOVED: &str = "Removed just now";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const BEFORE: &str = "What it said before";

const READ: &str = "Mark as read";

const SHOW: &str = "Show it";

const SHOW_ME: &str = "Show me";

const ROUTE: &str = "projects/route.md";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn route(body: &str) -> String {
    project("Route planner", &[]) + "\n" + body
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>, path: &str, shows: &str) -> Client {
    let mut client = s.client();
    client.open(web.address());
    client.shows("Wednesday 9 December");
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
    client.eval("globalThis.neverReloaded = true");
    client
}

#[track_caller]
fn never_reloaded(client: &mut Client) {
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true, "the page was loaded again");
}

fn highlighted(client: &mut Client) -> Value {
    client.eval("[...document.querySelectorAll('mark')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())")
}

const OPEN: &str = "(says, nth) => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const found = [];
    while (walker.nextNode()) {
        const at = walker.currentNode.parentElement;
        if (walker.currentNode.textContent.trim() === says && at.checkVisibility()) found.push(at);
    }
    found[nth].click();
}";

fn open(client: &mut Client, says: &str, nth: usize) {
    client.eval(&format!("({OPEN})({says:?}, {nth})"));
}

fn told(client: &mut Client) -> String {
    client.leaves().join(" ")
}

#[track_caller]
fn left_and_opened_again(client: &mut Client, shows: &str) {
    client.follow("Pinax");
    client.shows(TODAY);
    client.back();
    client.shows(shows);
    for says in [CHANGED, ADDED, REMOVED, NEW] {
        assert_eq!(blocks(client, says), Vec::<String>::new(), "{says}");
    }
    assert_eq!(highlighted(client), json!([]));
}

#[test]
fn ac122a_a_change_by_an_editor_another_pinax_or_git_reaches_the_open_page() {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.crypt_store();
    s.write(ROUTE, &route("Written first.\n"));
    s.commit_on("2026-12-01", "first");
    s.write(ROUTE, &route("Written second.\n"));
    s.commit_on("2026-12-02", "second");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Written second.");

    s.git(&["reset", "-q", "--hard", "HEAD~1"]).ok();
    client.shows("Written first.");
    s.write(ROUTE, &route("Written by an editor.\n"));
    client.shows("Written by an editor.");
    s.commit_on("2026-12-03", "third");
    let beside = s.store().join("projects/.route.md.swp");
    std::fs::write(&beside, route("Written beside and moved over.\n")).expect("a file beside");
    std::fs::rename(&beside, s.store().join(ROUTE)).expect("moved over");
    client.shows("Written beside and moved over.");
    s.pinax(&["set", "route", "next", "Call the harbour"]).ok();
    client.shows("Call the harbour");
    std::fs::create_dir_all(s.store().join("goals/deep")).expect("a folder");
    s.write("goals/deep/far.md", &(page("Sail far", "goal", "active", "2026-12-01", &[]) + "\nBy way of [[route]].\n"));
    client.shows("By way of Route planner.");
    std::fs::remove_file(s.store().join(ROUTE)).expect("a page removed");
    client.shows("There is no page here");
    s.write(ROUTE, &route("Written again.\n"));
    client.shows("Written again.");
    never_reloaded(&mut client);
    assert_eq!(client.complaints().iter().filter(|said| !said.contains("404")).count(), 0);
}

fn tells_changes(heard: &Heard, path: &str) -> bool {
    heard.status == 200 && heard.body.contains(path)
}

#[test]
fn ac122a_the_message_names_what_changed_and_holds_none_of_its_text_and_a_write_of_the_same_bytes_sends_nothing() {
    let s = store();
    s.write(ROUTE, &route("Opening words.\n"));
    s.write("projects/still.md", &project("Standing still", &[]));
    s.write("projects/other.md", &project("Another one", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Opening words.");
    let already = client.traffic().len();
    s.write("projects/still.md", &project("Standing still", &[]));
    let same = s.read("projects/still.md");
    let beside = s.store().join("projects/still.tmp");
    std::fs::write(&beside, same).expect("a file beside");
    std::fs::rename(&beside, s.store().join("projects/still.md")).expect("moved over");
    s.write("projects/other.md", &(project("Another one", &[]) + "\nKept to itself.\n"));
    client.shows("projects/other.md");
    let heard = client.traffic().split_off(already);
    let messages: Vec<&Heard> = heard.iter().filter(|h| tells_changes(h, "projects/other.md")).collect();
    assert!(!messages.is_empty(), "no answer names what changed: {heard:?}");
    assert!(!heard.iter().any(|h| h.body.contains("Kept to itself")), "text of the page was sent: {heard:?}");
    let but_the_side_bar = |h: &&Heard| !h.url.ends_with("/api/side");
    let titles = heard.iter().filter(but_the_side_bar).any(|h| h.body.contains("Another one"));
    assert!(!titles, "the title of a page that did not change on screen was sent: {heard:?}");
    let still = heard.iter().filter(but_the_side_bar).any(|h| tells_changes(h, "projects/still.md"));
    assert!(!still, "a write of the same bytes was told: {heard:?}");
    assert!(!heard.iter().any(|h| h.body.contains("still.tmp")), "{heard:?}");
    assert!(!client.text().contains("projects/still.md"), "{}", client.text());
    s.write("projects/third.md", &project("A third", &[]));
    client.shows("projects/third.md");
    let one = client.traffic().len() - already - heard.len();
    assert_eq!(heard.len(), one, "the write of the same bytes was answered as a change is: {heard:?}");
    for message in messages {
        assert_eq!(client.request(&message.method, &message.url, &[]).expect("an answer").status, 403, "with no token");
    }
}

const BODY: &str = "One is here. Two is here. Three is here.

## The plan

- First
- Second
  - Inside

| Port | Boats |
| --- | --- |
| North | 12 |
| South | 3 |

Last words.
";

#[test]
fn ac122b_the_block_that_changed_is_marked_its_sentences_highlighted_and_what_it_was_shown_on_request() {
    let s = store();
    s.write(ROUTE, &route(BODY));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Last words.");
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    let mut body = BODY.to_owned();
    for (from, to, block, sentence, was) in [
        (
            "Two is here.",
            "Two went away.",
            "One is here. Two went away. Three is here.",
            "Two went away.",
            "One is here. Two is here. Three is here.",
        ),
        (
            "One is here. Two went away. Three is here.",
            "One has gone. Two went away. Three has too.",
            "One has gone. Two went away. Three has too.",
            "One has gone.|Three has too.",
            "One is here. Two went away. Three is here.",
        ),
        ("The plan", "The plan of today", "The plan of today", "The plan of today", "The plan"),
        ("- Second", "- The second", "The second Inside", "The second", "Second"),
        ("| North | 12 |", "| North | 14 |", "North 14", "14", "North 12"),
    ] {
        body = body.replacen(from, to, 1);
        s.write(ROUTE, &route(&body));
        shows_a_block(&mut client, CHANGED);
        assert_eq!(blocks(&mut client, CHANGED), [block]);
        assert_eq!(highlighted(&mut client), json!(sentence.split('|').collect::<Vec<_>>()));
        let before = told(&mut client);
        client.click(BEFORE);
        let after = told(&mut client);
        let more = after.len() - before.len();
        assert_eq!((more, after.contains(was)), (was.len() + 1, true), "{was:?} is shown on request:\n{after}");
        left_and_opened_again(&mut client, "Last words.");
    }
    never_reloaded(&mut client);
}

#[test]
fn ac122b_an_added_block_is_marked_with_nothing_before_it_and_a_removed_one_leaves_a_line_that_shows_it() {
    let s = store();
    s.write(ROUTE, &route(BODY));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Last words.");
    let added = BODY.replace("## The plan", "Between the two.\n\n## The plan").replace("- First\n", "- First\n- Next\n");
    s.write(ROUTE, &route(&added));
    client.shows("Between the two.");
    assert_eq!(blocks(&mut client, ADDED), ["Between the two.", "Next"]);
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    let before = client.leaves();
    for nth in 0..2 {
        open(&mut client, ADDED, nth);
        assert_eq!(client.leaves(), before, "an added block has nothing before it to show");
    }
    left_and_opened_again(&mut client, "Last words.");

    s.write(ROUTE, &route(&added.replace("Between the two.\n\n", "").replace("| South | 3 |\n", "")));
    shows_a_block(&mut client, REMOVED);
    assert_eq!(blocks(&mut client, REMOVED).len(), 2);
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    let text = told(&mut client);
    assert!(!text.contains("Between the two.") && !text.contains("South"), "{text}");
    let places: Vec<usize> = text.match_indices(REMOVED).map(|(at, _)| at).collect();
    let at = |words: &str| text.find(words).unwrap_or_else(|| panic!("no {words:?} in {text}"));
    let order = [at("Three is here."), places[0], at("The plan"), at("North"), places[1], at("Last words.")];
    assert!(order.is_sorted(), "each line stands where its block was: {text}");
    open(&mut client, BEFORE, 0);
    client.shows("Between the two.");
    assert!(!client.leaves().contains(&"South".to_owned()), "the first line shows its own block");
    open(&mut client, BEFORE, 1);
    client.shows("South");
    left_and_opened_again(&mut client, "Last words.");
    let text = told(&mut client);
    assert!(!text.contains("Between the two.") && !text.contains("South"), "{text}");
}

#[test]
fn ac122b_what_stands_around_the_body_is_marked_too_and_a_mark_outlives_the_next_change() {
    let s = store();
    s.write(ROUTE, &(project("Route planner", &[("next", "Call the bank")]) + "\nOpening words.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Opening words.");
    s.write(ROUTE, &(project("Route planner", &[("next", "Call the harbour")]) + "\nOpening words.\n"));
    client.shows("Call the harbour");
    assert_eq!(highlighted(&mut client), json!(["Call the harbour"]));
    s.write("projects/child.md", &project("Child", &[("parent", "[[route]]")]));
    client.shows("Mentioned in");
    assert_eq!([CHANGED, ADDED].map(|says| blocks(&mut client, says).len()), [1, 1], "{}", client.text());
    left_and_opened_again(&mut client, "Mentioned in");
}

const NEW: &str = "New";

fn rows(client: &mut Client, named: &str) -> Vec<String> {
    client.items(named).iter().map(|leaves| leaves.join(" | ")).collect()
}

const KNOWN: &str = "
## Milestones

- [ ] 2026-12-20 — Off we go
- [ ] 2026-12-30 — Back again

## Decisions

### Go by sea — 2026-12-02

It is near.

### ~~Go by land~~ — 2026-11-11

It was far.

## All of it

";

#[test]
fn ac138i_what_a_page_is_read_as_is_marked_where_it_stands() {
    let s = store();
    let list: String = (1..=15).map(|n| format!("- Item {n}\n")).collect();
    let mut page = project("Route planner", &[("tags", "[sea]"), ("due", "2026-12-20")]) + KNOWN + &list;
    s.write(ROUTE, &page);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "0 of 2 reached");
    for (from, to, block, fresh) in [
        ("- [ ] 2026-12-20 — Off", "- [x] 2026-12-20 — Off", "Off we go 20 December", None),
        ("Back again", "Home again", "Home again 30 December", Some("Home again")),
        ("It is near.", "It is near. It is calm.", "Go by sea 2 December It is near. It is calm.", Some("It is calm.")),
        ("### Go by sea — 2026-12-02", "### Go by sea — 2026-12-03", "Go by sea 3 December It is near. It is calm.", None),
        ("### Go by sea", "### Take Sam — 2026-12-08\n\nSam knows.\n\n### Go by sea", "Take Sam 8 December Sam knows.", None),
        ("status: active", "status: blocked", "Blocked", Some("Blocked")),
        ("due: 2026-12-20", "due: 2026-12-04", "5 days late", Some("5 days late")),
        ("tags: [sea]", "tags: [sea, land]", "sea, land", None),
        ("- Item 14\n", "- The last but one\n", "The last but one", Some("The last but one")),
    ] {
        assert!(page.contains(from), "{from:?}");
        page = page.replacen(from, to, 1);
        s.write(ROUTE, &page);
        let says = if to.starts_with("### Take Sam") { ADDED } else { CHANGED };
        client.until(&format!("[...document.querySelectorAll('main *')].some((at) => at.textContent === {says:?})"));
        assert_eq!(blocks(&mut client, says), [block], "{from:?} to {to:?}");
        if let Some(fresh) = fresh {
            assert_eq!(highlighted(&mut client), json!([fresh]), "{from:?} to {to:?}");
        }
        assert!(!client.text().contains(REMOVED), "{}", client.text());
        left_and_opened_again(&mut client, "of 2 reached");
    }
    client.shows("1 of 2 reached");
    s.write(ROUTE, &page.replace("### Take Sam — 2026-12-08\n\nSam knows.\n\n", ""));
    shows_a_block(&mut client, REMOVED);
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    open(&mut client, BEFORE, 0);
    client.shows("Sam knows.");
    left_and_opened_again(&mut client, "of 2 reached");
    s.write("log.md", "# Log\n\n- 2026-12-08 — sailed [[route]]\n");
    client.shows("sailed");
    assert_eq!(blocks(&mut client, NEW), ["8 December sailed Route planner"]);
    never_reloaded(&mut client);

    let older: String = (1..=7).map(|n| format!("\n### Choice {n} — 2026-11-0{n}\n")).collect();
    let page = page.replace("## Decisions\n", &format!("## Decisions\n{older}"));
    s.write(ROUTE, &page);
    client.goto(&format!("{}/{ROUTE}", web.origin()));
    client.shows("Show 5 more");
    s.write(ROUTE, &page.replace("\n### Choice 1 — 2026-11-01\n", ""));
    shows_a_block(&mut client, REMOVED);
}

fn picks(client: &mut Client) -> Vec<String> {
    rows(client, "Late")
}

#[test]
fn ac122c_on_the_day_a_pick_new_or_read_differently_is_marked_until_read_or_left_and_one_gone_leaves_no_line() {
    let s = store();
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06")]));
    s.write("projects/o3.md", &project("Sign the form", &[("due", "2026-12-07")]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Sign the form");
    client.eval("globalThis.neverReloaded = true");
    s.write("projects/o4.md", &project("Book the train", &[("due", "2026-12-04")]));
    client.shows("Book the train");
    let marked = |client: &mut Client| {
        let marked: Vec<String> =
            picks(client).into_iter().filter(|row| row.split(" | ").any(|leaf| leaf == JUST_CHANGED || leaf == NEW)).collect();
        marked
    };
    let new = "Book the train | New | 5 days late";
    assert_eq!(marked(&mut client), [new]);
    s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06"), ("next", "Find them")]));
    client.shows("Next: Find them");
    let other = "Return the keys | Changed just now | Next: Find them | 3 days late";
    assert_eq!(marked(&mut client), [new, other], "a mark stays");
    assert_eq!(client.eval("document.querySelectorAll('main summary').length"), 0, "no earlier text is offered");
    std::fs::remove_file(s.store().join("projects/o1.md")).expect("a page removed");
    client.gone("Renew the lease");
    assert_eq!((picks(&mut client).len(), marked(&mut client).len()), (3, 2));
    let text = client.text();
    assert!(!text.contains(JUST_REMOVED) && !text.contains("projects/o1.md"), "{text}");
    client.click(READ);
    client.gone(JUST_CHANGED);
    assert_eq!((picks(&mut client).len(), marked(&mut client).len()), (3, 0));

    s.write("projects/o3.md", &project("Sign the form", &[("due", "2026-12-07"), ("next", "Find a pen")]));
    client.shows(JUST_CHANGED);
    client.follow("Sign the form");
    client.shows("Find a pen");
    client.gone(JUST_CHANGED);
    client.back();
    client.shows("Return the keys");
    assert_eq!(marked(&mut client), Vec::<String>::new(), "the screen was left");
    never_reloaded(&mut client);
}

#[test]
fn ac137h_a_row_new_or_read_differently_is_marked_in_the_group_it_is_in_now_and_in_the_lists() {
    let s = store();
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Paint the hall");
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-05")]));
    client.shows(JUST_CHANGED);
    assert_eq!(rows(&mut client, "Late"), ["Book the train | Changed just now | 4 days late"]);
    assert_eq!(rows(&mut client, "Soon"), Vec::<String>::new());
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("next", "Wait")]));
    s.write("projects/b2.md", &page("Sweep the yard", "project", "blocked", "2026-12-01", &[]));
    client.shows("Sweep the yard");
    client.shows("Next: Wait");
    assert_eq!(
        rows(&mut client, "Waiting and blocked"),
        ["Paint the hall | Changed just now | Blocked | Next: Wait", "Sweep the yard | New | Blocked"]
    );
    assert_eq!(client.eval("document.querySelectorAll('main summary').length"), 0, "no earlier text is offered");
    client.follow("Sweep the yard");
    client.shows("owner");
    assert_eq!(client.eval("location.pathname"), "/projects/b2.md");
}

fn long() -> Vec<String> {
    (1..=80).map(|n| format!("Paragraph {n} is here.")).collect()
}

const TOP: &str = "(says) => Math.round([...document.querySelectorAll('main *')].findLast((at) => at.textContent.includes(says))
    .getBoundingClientRect().top)";

const IN_VIEW: &str = "(says) => new Promise((done) => {
    let frames = 0;
    const look = () => {
        const at = [...document.querySelectorAll('main *')].findLast((at) => at.textContent.includes(says));
        const { top, bottom } = at.getBoundingClientRect();
        const seen = top < innerHeight && bottom > 0;
        if (seen || ++frames > 120) done(seen);
        else requestAnimationFrame(look);
    };
    look();
})";

#[test]
fn ac122d_a_change_out_of_view_moves_nothing_and_a_line_offers_to_show_it() {
    let s = store();
    let mut body = long();
    s.write(ROUTE, &route(&body.join("\n\n")));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Paragraph 80 is here.");
    let middle = "Paragraph 40 is here.";
    for (at, new) in [(3, "Slipped in above."), (75, "Slipped in below.")] {
        left_and_opened_again(&mut client, "Paragraph 80 is here.");
        client.eval(&format!("window.scrollBy(0, ({TOP})({middle:?}) - 300)"));
        let before = client.eval(&format!("({TOP})({middle:?})"));
        body.insert(at, new.to_owned());
        s.write(ROUTE, &route(&body.join("\n\n")));
        client.shows(SHOW_ME);
        assert_eq!(client.eval(&format!("({TOP})({middle:?})")), before, "{new} moved what is read");
        assert_eq!(client.eval(&format!("({TOP})({new:?}) > innerHeight || ({TOP})({new:?}) < 0")), true);
        client.click(SHOW_ME);
        assert_eq!(client.eval(&format!("({IN_VIEW})({new:?})")), true, "{new} is brought into view");
        assert_eq!(blocks(&mut client, ADDED), [new]);
    }
    client.eval("window.scrollTo(0, 0)");
    body[0] = "The first is seen as it changes.".to_owned();
    s.write(ROUTE, &route(&body.join("\n\n")));
    client.shows("The first is seen as it changes.");
    assert!(!client.leaves().contains(&SHOW.to_owned()), "a page's own change is told by its one line");
    never_reloaded(&mut client);
}

#[test]
fn ac122d_a_pick_that_changes_out_of_view_moves_nothing_and_a_line_offers_to_show_it() {
    let s = store();
    s.write("pinax.toml", "[day]\npick_max = 20\n");
    for n in 10..30 {
        s.write(&format!("projects/o{n}.md"), &project(&format!("Errand {n}"), &[("due", "2026-12-05")]));
    }
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Errand 29");
    let middle = "Errand 20";
    client.eval(&format!("window.scrollBy(0, ({TOP})({middle:?}) - 300)"));
    let before = client.eval(&format!("({TOP})({middle:?})"));
    s.write("projects/first.md", &project("Renew the lease", &[("due", "2026-12-01")]));
    client.shows(SHOW);
    assert!(client.text().contains("projects/first.md"), "the line names the page: {}", client.text());
    assert_eq!(client.eval(&format!("({TOP})({middle:?})")), before, "a new first pick moved what is read");
    client.click(SHOW);
    assert_eq!(client.eval(&format!("({IN_VIEW})('Renew the lease')")), true);
    assert_eq!(blocks(&mut client, NEW), ["Renew the lease 8 days late"]);
    assert_eq!(client.eval("location.pathname"), "/");
}

#[test]
fn ac122d_the_lines_of_many_pages_cover_nothing_of_the_end_of_the_page() {
    let s = store();
    s.write(ROUTE, &route(&long().join("\n\n")));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Paragraph 80 is here.");
    for nth in 0..8 {
        s.write(&format!("projects/other-{nth}.md"), &project(&format!("Other {nth}"), &[]));
    }
    client.shows("projects/other-7.md changed.");
    client.eval("window.scrollTo(0, document.documentElement.scrollHeight)");
    let is_clear = format!(
        "(() => {{ const last = [...document.querySelectorAll('p')].find((at) => at.textContent === 'Paragraph 80 is here.')
            const lines = [...document.querySelectorAll('button')].find((at) => at.textContent === {SHOW:?}).closest('[aria-live]')
            return last.getBoundingClientRect().bottom <= lines.getBoundingClientRect().top }})()"
    );
    assert_eq!(client.eval(&is_clear), true, "the last paragraph is read above the lines");
}

#[test]
fn ac122d_a_change_to_a_page_the_screen_does_not_show_is_a_line_that_opens_it() {
    let s = store();
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write(ROUTE, &route("Opening words.\n"));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    let place = "JSON.stringify([...document.querySelectorAll('h1, li')].map((at) => at.getBoundingClientRect().top))";
    let (before, rows) = (client.eval(place), picks(&mut client));
    s.write(ROUTE, &route("Opening words. More of them.\n"));
    client.shows(ROUTE);
    assert_eq!((client.eval(place), picks(&mut client)), (before, rows));
    assert_eq!(blocks(&mut client, JUST_CHANGED), Vec::<String>::new());
    client.click(SHOW);
    client.shows("Opening words. More of them.");
    assert_eq!(client.eval("location.pathname"), "/projects/route.md");
    client.back();
    client.shows("Renew the lease");
    assert!(!client.leaves().contains(&SHOW.to_owned()), "a line followed is gone");
}

const HOLD_THE_NEXT_ANSWER: &str = "((method) => {
    const real = globalThis.fetch;
    globalThis.asked = new Promise((asked) => {
        globalThis.fetch = (at, given) => {
            const answer = real(at, given);
            if (given?.method !== method || !/^.api.(day|page|list)/.test(at)) return answer;
            globalThis.fetch = real;
            return new Promise((done) => {
                globalThis.release = () => done(answer);
                asked(true);
            });
        };
    });
})";

const RELEASE: &str = "new Promise((done) => {
    release();
    let frames = 0;
    const next = () => (++frames > 20 ? done(null) : requestAnimationFrame(next));
    next();
})";

fn hold_the_next_answer(client: &mut Client, method: &str) {
    client.eval(&format!("({HOLD_THE_NEXT_ANSWER})({method:?})"));
}

#[test]
fn ac122c_a_mark_read_while_a_change_is_on_its_way_stays_read() {
    let s = store();
    let pick = |title: &str, next: &str| project(title, &[("due", "2026-12-05"), ("next", next)]);
    s.write("projects/o1.md", &pick("Renew the lease", "Ask"));
    s.write("projects/o2.md", &pick("Return the keys", "Look"));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Next: Look");
    s.write("projects/o1.md", &pick("Renew the lease", "Sign"));
    client.shows(JUST_CHANGED);
    hold_the_next_answer(&mut client, "POST");
    s.write("projects/o2.md", &pick("Return the keys", "Find them"));
    client.eval("asked");
    client.click(READ);
    client.gone(JUST_CHANGED);
    client.eval(RELEASE);
    client.shows("Next: Find them");
    assert_eq!(blocks(&mut client, JUST_CHANGED), ["Return the keys Next: Find them 4 days late"]);
}

#[test]
fn ac146g_a_markdown_file_that_is_no_page_keeps_its_words_and_is_marked_as_read() {
    let s = store();
    let note = "raw/note.md";
    s.write(note, "One is here.\n\nTwo is here.\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, note, "Two is here.");
    s.write(note, "One went away.\n");
    client.shows("One went away.");
    assert_eq!([JUST_CHANGED, JUST_REMOVED].map(|says| blocks(&mut client, says).len()), [1, 1]);
    for says in [CHANGED, REMOVED, BEFORE, "Changed since you last looked:"] {
        assert!(!client.leaves().iter().any(|leaf| leaf.starts_with(says) && !leaf.ends_with("just now")), "{says}");
    }
    client.click(READ);
    client.gone("just now");
    assert_eq!(highlighted(&mut client), json!([]));
}

#[test]
fn ac122c_a_screen_returned_to_while_answers_are_on_their_way_is_up_to_date_and_unmarked() {
    let s = store();
    let lease = |next: &str| project("Renew the lease", &[("due", "2026-12-05"), ("next", next)]);
    s.write("projects/o1.md", &lease("Ask"));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Next: Ask");
    s.write("resources/notes.md", &page("Notes", "resource", "active", "2026-12-01", &[]));
    client.shows("resources/notes.md");
    client.follow("Renew the lease");
    client.shows("owner");
    s.write("projects/o1.md", &lease("Sign"));
    client.shows("Sign");
    hold_the_next_answer(&mut client, "GET");
    client.back();
    client.eval("asked");
    client.click(READ);
    client.eval(RELEASE);
    client.shows("Next: Sign");
    assert!(!told(&mut client).contains(JUST_CHANGED), "{}", client.text());

    client.follow("Renew the lease");
    client.shows("owner");
    hold_the_next_answer(&mut client, "POST");
    s.write("projects/o1.md", &lease("Send"));
    client.eval("asked");
    client.eval("globalThis.releaseTheFirst = release");
    hold_the_next_answer(&mut client, "GET");
    client.back();
    client.eval("asked");
    client.eval("releaseTheFirst()");
    client.shows("Next: Send");
    assert!(!told(&mut client).contains(JUST_CHANGED), "{}", client.text());
    client.eval(RELEASE);
    assert!(!told(&mut client).contains(JUST_CHANGED), "{}", client.text());
    client.shows("Next: Send");
}

fn unlocked_store() -> (Sandbox, String) {
    let s = Sandbox::new().at(NOW).with_dstask();
    let due = project("Renew the lease", &[("due", "2026-12-05")]) + "\nWith the landlord.\n";
    let key = s.clone_unlocked(&[("projects/open.md", &due)]);
    (s, key)
}

const EVERYWHERE: &str = "document.body.textContent";

#[track_caller]
fn holds_nothing_of_the_store(client: &mut Client) {
    let text = client.eval(EVERYWHERE).as_str().expect("a text").to_owned();
    for word in ["Renew", "landlord", "Changed", "projects/"] {
        assert!(!text.contains(word), "{word:?} in {text}");
    }
}

#[test]
fn ac122e_a_store_locked_while_the_browser_is_open_replaces_every_screen_with_the_locked_page() {
    let (s, key) = unlocked_store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    client.follow("Renew the lease");
    client.shows("With the landlord.");
    client.eval("globalThis.neverReloaded = true");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    holds_nothing_of_the_store(&mut client);
    assert!(client.text().contains("pinax encrypt --unlock"), "{}", client.text());
    client.back();
    client.shows("Your store is locked");
    holds_nothing_of_the_store(&mut client);
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows("Renew the lease");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    holds_nothing_of_the_store(&mut client);
    never_reloaded(&mut client);
}

#[test]
fn ac122e_an_answer_on_its_way_when_the_store_locks_brings_nothing_back() {
    let (s, _) = unlocked_store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    client.eval("globalThis.neverReloaded = true");
    hold_the_next_answer(&mut client, "POST");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.eval("asked");
    client.follow("Renew the lease");
    client.shows("Your store is locked");
    client.eval(RELEASE);
    client.back();
    client.shows("Your store is locked");
    client.gone("Renew the lease");
    holds_nothing_of_the_store(&mut client);
    never_reloaded(&mut client);
}

#[test]
fn ac122e_a_page_still_loading_when_the_store_locks_never_shows_what_it_read() {
    let (s, _) = unlocked_store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    hold_the_next_answer(&mut client, "GET");
    client.follow("Renew the lease");
    client.eval("asked");
    client.back();
    client.shows("Renew the lease");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    client.eval(RELEASE);
    holds_nothing_of_the_store(&mut client);
}

const UNLOCKING: &str = "Another command is unlocking it. This page opens by itself once it is unlocked.";

#[test]
fn ac133b_every_screen_waits_for_the_unlock_and_shows_with_no_reload_when_it_ends() {
    let (s, _) = unlocked_store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    client.follow("Renew the lease");
    client.shows("With the landlord.");
    client.eval("globalThis.neverReloaded = true");
    let lock = s.hold_unlock_lock(&s.store());
    s.write(ROUTE, &route("Opening words.\n"));
    client.shows(UNLOCKING);
    client.shows("Your store is locked");
    holds_nothing_of_the_store(&mut client);
    client.back();
    client.shows(UNLOCKING);
    holds_nothing_of_the_store(&mut client);
    drop(lock);
    client.shows("Renew the lease");
    client.gone(UNLOCKING);
    client.follow("Renew the lease");
    client.shows("With the landlord.");
    client.back();
    client.shows("Wednesday 9 December");
    never_reloaded(&mut client);
    assert_eq!(client.complaints(), Vec::<String>::new());
}

const PASS_THE_BOUND: &str = "((locked) => {
    const real = globalThis.fetch;
    const waiting = new Set();
    globalThis.fetch = (at, given) => {
        const answer = real(at, given);
        if (at.startsWith('/api/changes')) return answer;
        return new Promise((done, failed) => {
            const pass = () => done(new Response(locked));
            waiting.add(pass);
            answer.finally(() => waiting.delete(pass)).then(done, failed);
        });
    };
    globalThis.isWaiting = () => waiting.size > 0;
    globalThis.passTheBound = () => waiting.forEach((pass) => pass());
})";

const UNLOCK: &str = "Run pinax encrypt --unlock in a terminal.";

#[test]
fn ac133b_the_browser_told_the_wait_passed_its_bound_shows_the_locked_page_it_is_told() {
    let (s, key) = unlocked_store();
    s.pinax(&["encrypt", "--lock"]).ok();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows(UNLOCK);
    let heard = client.traffic();
    let locked = heard.iter().find(|h| h.body.contains("--unlock")).expect("the answer of a locked store").body.clone();
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows("Renew the lease");
    client.eval(&format!("({PASS_THE_BOUND})({locked:?})"));
    let lock = s.hold_unlock_lock(&s.store());
    s.write(ROUTE, &route("Opening words.\n"));
    client.shows(UNLOCKING);
    client.until("isWaiting()");
    client.eval("passTheBound()");
    client.shows(UNLOCK);
    client.gone(UNLOCKING);
    holds_nothing_of_the_store(&mut client);
    s.write(ROUTE, &route("Closing words.\n"));
    client.shows(UNLOCKING);
    drop(lock);
    client.shows("Renew the lease");
}

#[test]
fn ac122b_marks_and_lines_read_in_light_and_dark_at_700_pixels() {
    let s = store();
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/hub.md", &project("The hub", &[]));
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let body = BODY.replace("Two is here.", "Two is at [[hub]] with `a name`.");
        s.write(ROUTE, &route(&body));
        s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (700, 800));
        client.shows("Renew the lease");
        s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-04")]));
        client.shows(JUST_CHANGED);
        s.write("projects/hub.md", &(project("The hub", &[]) + &format!("\nIn {scheme}.\n")));
        client.shows("projects/hub.md");
        fits(&mut client, scheme);
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.shows("Last words.");
        let body = body.replace("with `a name`", "with [[nowhere]] and `another`").replace("| South | 3 |\n", "");
        s.write(ROUTE, &route(&body.replace("- First\n", "").replace("| North | 12 |", "| North | [[hub]] |")));
        shows_a_block(&mut client, REMOVED);
        client.eval("document.querySelectorAll('summary').forEach((at) => at.click())");
        fits(&mut client, scheme);
    }
}

#[track_caller]
fn fits(client: &mut Client, scheme: &str) {
    let audit = client.audit();
    assert_eq!((&audit["violations"], &audit["incomplete"]), (&json!([]), &json!([])), "in {scheme}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    assert_eq!(client.eval(overflow), 0, "in {scheme}");
    assert_eq!(client.complaints(), Vec::<String>::new());
}

const SHAPE: &str = "(() => [...document.querySelectorAll('[aria-busy=\"true\"] *')]
    .filter((at) => at.checkVisibility() && at.childElementCount === 0 && !at.textContent)
    .map((at) => at.getBoundingClientRect())
    .map(({ left, top, width, height }) => [left, top, width, height].map(Math.round)))()";

const STANDS_IN: &str = "[...document.querySelectorAll('body *')]
    .filter((at) => !at.closest('header, nav, [role=\"tree\"], [role=\"dialog\"], script, style') && at.textContent !== 'Your work')
    .filter((at) => at.checkVisibility({ visibilityProperty: true }) && at.childElementCount === 0)
    .filter((at) => at.closest('svg, [aria-busy], [role=\"progressbar\"], [role=\"status\"]') || at.textContent.trim() ||
        getComputedStyle(at).backgroundImage !== 'none' ||
        (at.clientHeight > 0 && at.clientHeight < 200 && !/, 0\\)$|transparent/.test(getComputedStyle(at).backgroundColor)))
    .map((at) => at.outerHTML.slice(0, 200))";

const COLUMNS: &str = "(() => {
    const seen = [...document.querySelectorAll('[class*=\"PageLayout-Content\"], [class*=\"PageLayout-Pane\"]')]
        .filter((at) => at.checkVisibility() && at.getBoundingClientRect().width > 0 && at.innerHTML);
    return seen.map((at) => at.getBoundingClientRect()).map(({ left, right }) => [left, right].map(Math.round));
})()";

const TITLE: &str = "(() => {
    const { left, top, bottom } = [...document.querySelectorAll('h1')].find((at) => at.checkVisibility()).getBoundingClientRect();
    return [left, top, bottom].map(Math.round);
})()";

const STOPPED: &str = "Pinax has stopped";

const NOT_FOLLOWED: &str = "Pinax cannot follow your store";

const CUT_THE_CHANGES: &str = "(() => {
    const real = globalThis.fetch;
    globalThis.fetch = (at, given) =>
        at.startsWith('/api/changes') ? Promise.reject(new TypeError('cut')) : real(at, given);
})()";

const OVER_THE_SCREEN: &str = "(says) => {
    const seen = (of, words) => [...document.querySelectorAll(of)].find((at) => at.checkVisibility() && at.textContent.includes(words));
    const line = seen('h2', says)?.getBoundingClientRect();
    const title = seen('h1', '')?.getBoundingClientRect();
    return !!line && !!title && line.top >= 0 && line.bottom <= title.top;
}";

const GROUND_OF: &str = "(says) => {
    let at = [...document.querySelectorAll('h2')].find((at) => at.checkVisibility() && at.textContent === says);
    const ground = () => getComputedStyle(at).backgroundColor.match(/[\\d.]+/g).map(Number);
    while (ground()[3] === 0) at = at.parentElement;
    return ground();
}";

#[track_caller]
fn is_a_yellow_line_over_the_screen(client: &mut Client, says: &str) {
    assert_eq!(client.eval(&format!("({OVER_THE_SCREEN})({says:?})")), true, "the line is over the screen");
    let ground = client.eval(&format!("({GROUND_OF})({says:?})"));
    let [red, green, blue] = [0, 1, 2].map(|at| ground[at].as_f64().expect("a colour"));
    assert!(red > green && green > blue + 20.0, "expected yellow, not {ground}");
}

#[track_caller]
fn stopped_since(client: &mut Client, at: &str, shows: &str) {
    client.shows(STOPPED);
    let text = client.text();
    for words in
        [&format!("as it was at {at}."), "Run pinax web again and open the address it prints.", shows]
    {
        assert!(text.contains(words), "expected {words:?} in:\n{text}");
    }
    is_a_yellow_line_over_the_screen(client, STOPPED);
}

#[track_caller]
fn waits_in_its_shape(client: &mut Client, screen: &str) -> Vec<Value> {
    client.time_passes(299);
    assert_eq!(client.eval(STANDS_IN), json!([]), "{screen}: nothing stands in for it before 300 ms");
    client.time_passes(1);
    client.until(&format!("{SHAPE}.length > 0"));
    client.time_passes(60_000);
    let shape = client.eval(SHAPE).as_array().expect("its parts").clone();
    assert!(shape.len() > 4, "{screen}: a title and what is under it: {shape:?}");
    shape
}

#[track_caller]
fn came_where_its_shape_was(client: &mut Client, screen: &str, shape: &[Value]) {
    client.until(&format!("{SHAPE}.length === 0"));
    let title = client.eval(TITLE);
    let [left, top, bottom] = [0, 1, 2].map(|at| title[at].as_i64().expect("a place"));
    let lies_there = |held: &Value| {
        let [x, y, height] = [0, 1, 3].map(|at| held[at].as_i64().expect("a place"));
        x == left && (top..=bottom).contains(&(y + height / 2))
    };
    assert!(shape.iter().any(lies_there), "{screen}: nothing of {shape:?} stood for {title}");
}

#[test]
fn ac142a_a_screen_not_there_within_300_ms_shows_its_shape_until_it_is_and_no_sooner() {
    let s = store();
    s.write(ROUTE, &route("Opening words.\n"));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Wednesday 9 December");
    client.time_stands_still("2026-12-09T14:32:00");
    client.hold_answers("/api/day");
    client.reload();
    client.shows("Your work");
    let first = waits_in_its_shape(&mut client, "the first load");
    client.let_answers_come();
    client.shows("Wednesday 9 December");
    came_where_its_shape_was(&mut client, "the first load", &first);
    let mut shapes = Vec::new();
    for (link, before, shows) in [
        ("Projects 1", "Nothing is late", "Active"),
        ("Route planner", "Active", "Opening words."),
        ("Today", "Opening words.", "Nothing is late"),
    ] {
        hold_the_next_answer(&mut client, "GET");
        client.follow(link);
        client.eval("asked");
        client.gone(before);
        let shape = waits_in_its_shape(&mut client, link);
        let columns = client.eval(COLUMNS);
        client.eval("release()");
        client.shows(shows);
        client.until(&format!("{SHAPE}.length === 0"));
        assert_eq!(client.eval(COLUMNS), columns, "{link}: what is beside what");
        came_where_its_shape_was(&mut client, link, &shape);
        assert!(!shapes.contains(&shape), "{link} has the shape of another kind of screen");
        shapes.push(shape);
    }
    assert_eq!(shapes[2], first, "the day has one shape");
    client.follow("Projects 1");
    client.shows("Active");
    client.time_passes(1000);
    assert_eq!(client.eval(&format!("{SHAPE}.length")), 0, "a quick screen never shows its shape");
}

#[test]
fn ac142b_when_the_run_ends_a_line_over_the_screen_says_since_when_and_what_to_type_and_the_screen_stays() {
    let s = store();
    let lease = |next: &str| project("Renew the lease", &[("due", "2026-12-05"), ("next", next)]);
    s.write("projects/o1.md", &lease("Ask"));
    s.write(ROUTE, &route("Opening words.\n"));
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Next: Ask");
    client.clock_says("2026-12-09T14:32:00");
    client.reload();
    client.shows("Next: Ask");
    client.follow("Renew the lease");
    client.shows("owner");
    client.clock_says("2026-12-09T14:36:00");
    s.write(ROUTE, &route("Opening words. More of them.\n"));
    client.shows(ROUTE);
    assert!(!client.text().contains(STOPPED), "{}", client.text());
    client.clock_says("2026-12-09T14:40:00");
    web.interrupt().ok();
    stopped_since(&mut client, "14:40", "Ask");
    client.clock_says("2026-12-09T14:50:00");
    client.back();
    client.shows("Next: Ask");
    stopped_since(&mut client, "14:32", "Next: Ask");
    let again = s.serve(&[]);
    client.goto(again.address());
    client.shows("Next: Ask");
    s.write("projects/o1.md", &lease("Sign"));
    client.shows("Next: Sign");
    assert!(!client.text().contains(STOPPED), "{}", client.text());
}

#[test]
fn ac142b_the_line_stays_in_view_of_a_reader_far_down_the_page_and_moves_nothing_read() {
    let s = store();
    s.write(ROUTE, &route(&long().join("\n\n")));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Paragraph 80 is here.");
    let middle = "Paragraph 40 is here.";
    client.eval(&format!("window.scrollBy(0, ({TOP})({middle:?}) - 300)"));
    let before = client.eval(&format!("({TOP})({middle:?})"));
    web.interrupt().ok();
    client.shows(STOPPED);
    let in_view = "[...document.querySelectorAll('h2')].some((at) => at.textContent === 'Pinax has stopped' && at.getBoundingClientRect().top >= 0 && at.getBoundingClientRect().bottom <= innerHeight)";
    client.until(in_view);
    assert_eq!(client.eval(&format!("({TOP})({middle:?})")), before, "the line moved what is read");
}

#[test]
fn ac142b_far_down_a_sheet_the_line_covers_no_part_of_its_sections_and_starts_where_the_sheet_does() {
    let s = store();
    s.write(ROUTE, &route(&format!("## Why\n\n{0}\n\n## How\n\n{0}\n", long().join("\n\n"))));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Paragraph 80 is here.");
    web.interrupt().ok();
    client.shows(STOPPED);
    let place = |of: &str| format!("document.querySelector('{of}').getBoundingClientRect()");
    let (line, bar) = (place("[aria-live] section"), place("nav[aria-label=\"Sections\"]"));
    for width in [1440, 760] {
        client.resize(width, 900);
        client.eval("scrollTo(0, 2000)");
        client.until(&format!("scrollY > 1000 && ({bar}.bottom <= 0 || {bar}.top >= {line}.bottom)"));
        client.eval("document.querySelectorAll('nav[aria-label=\"Sections\"] a')[1].click()");
        client.until(&format!(
            "[...document.querySelectorAll('h2')].some((at) => at.textContent === 'How' && at.getBoundingClientRect().top >= {line}.bottom && at.getBoundingClientRect().top < innerHeight / 2)"
        ));
        client.eval("scrollTo(0, 0)");
        client.until(&format!("{line}.left === {bar}.left"));
    }
}

#[test]
fn ac142b_a_screen_followed_again_after_a_reload_has_no_line() {
    let s = store();
    s.write(ROUTE, &route("Opening words.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Opening words.");
    client.eval(CUT_THE_CHANGES);
    s.write(ROUTE, &route("Opening words. More of them.\n"));
    client.shows(STOPPED);
    client.shows("Opening words. More of them.");
    client.clock_says("2026-12-09T14:50:00");
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    client.shows("as it was at 14:50.");
    client.back();
    client.shows("Opening words. More of them.");
    client.reload();
    client.shows("Opening words. More of them.");
    s.write(ROUTE, &route("Other words.\n"));
    client.shows("Other words.");
    assert!(!client.text().contains(STOPPED), "{}", client.text());
}

#[test]
fn ac142b_a_store_that_cannot_be_followed_is_read_under_a_line_that_says_since_when_and_what_to_type() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("There is no store here");
    assert!(!client.text().contains(NOT_FOLLOWED), "{}", client.text());
    s.clean_store();
    s.write(ROUTE, &route("Opening words.\n"));
    client.clock_says("2026-12-09T14:32:00");
    client.goto(&format!("{}/{ROUTE}", web.origin()));
    client.shows(NOT_FOLLOWED);
    client.shows("Opening words.");
    let text = client.text();
    for words in ["as it was at 14:32.", "Stop pinax web, run it again, and open the new address it prints."] {
        assert!(text.contains(words), "expected {words:?} in:\n{text}");
    }
    assert!(!text.contains(STOPPED), "{text}");
    is_a_yellow_line_over_the_screen(&mut client, NOT_FOLLOWED);
    client.clock_says("2026-12-09T14:50:00");
    web.interrupt().ok();
    stopped_since(&mut client, "14:32", "Opening words.");
    assert!(!client.text().contains(NOT_FOLLOWED), "{}", client.text());
    let again = s.serve(&[]);
    client.goto(again.address());
    client.shows("Wednesday 9 December");
    s.write("projects/new.md", &project("Sign the form", &[("due", "2026-12-07")]));
    client.shows("Sign the form");
    assert!(!client.text().contains(NOT_FOLLOWED), "{}", client.text());
}

#[test]
fn ac142b_a_store_the_system_cannot_watch_says_so_on_the_screen_and_in_the_terminal() {
    let s = store();
    s.write(ROUTE, &route("Opening words.\n"));
    let shut = s.store().join("raw/shut");
    std::fs::create_dir_all(&shut).expect("a folder");
    std::fs::set_permissions(&shut, Permissions::from_mode(0o000)).expect("a folder nobody may read");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Opening words.");
    client.shows(NOT_FOLLOWED);
    let said = web.interrupt().stderr;
    client.shows(STOPPED);
    std::fs::set_permissions(&shut, Permissions::from_mode(0o700)).expect("a folder to remove");
    assert!(said.contains("pinax: the store cannot be watched ("), "{said}");
    assert!(said.contains("): a change shows when the page is loaded again"), "{said}");
}

#[test]
fn ac142b_a_locked_store_no_longer_followed_does_not_say_it_opens_by_itself() {
    let (s, _) = unlocked_store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("This page opens by itself once it is unlocked.");
    web.interrupt().ok();
    client.shows(STOPPED);
    let text = client.text();
    assert!(text.contains("Your store is locked") && !text.contains("opens by itself"), "{text}");
}

#[test]
fn ac142b_a_run_that_ends_over_a_screen_of_no_store_says_so_and_asks_for_no_reload() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Then reload this page.");
    web.interrupt().ok();
    client.shows(STOPPED);
    let text = client.text();
    assert!(text.contains("There is no store here") && !text.contains("reload this page"), "{text}");
}

#[test]
fn ac142c_a_store_not_followed_that_is_being_unlocked_still_says_it_opens_by_itself() {
    let (s, _) = unlocked_store();
    let aside = s.root().join("aside");
    std::fs::rename(s.store(), &aside).expect("the store set aside");
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("There is no store here");
    std::fs::rename(&aside, s.store()).expect("the store put back");
    let lock = s.hold_unlock_lock(&s.store());
    client.reload();
    client.shows(UNLOCKING);
    assert!(!client.text().contains(NOT_FOLLOWED), "{}", client.text());
    drop(lock);
    client.shows("Renew the lease");
    client.shows(NOT_FOLLOWED);
}

#[test]
fn ac142c_a_path_that_holds_a_backquote_is_told_apart_from_the_words() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Wednesday 9 December");
    client.goto(&format!("{}/projects/a%60b.md", web.origin()));
    client.shows("There is no page here");
    let codes = "[...document.querySelectorAll('main code')].map((at) => at.textContent)";
    assert_eq!(client.eval(codes), json!(["projects/a`b.md"]));
}

#[test]
fn ac142a_a_page_awaited_offers_no_session_until_it_is_known_to_be_one() {
    let with_hc = Sandbox::new().at(NOW).with_hc();
    with_hc.clean_store();
    for (s, offered) in [(store(), "Agent sessions are off"), (with_hc, "Start a session")] {
        s.write(ROUTE, &route("Opening words.\n"));
        s.write("projects/quay.md", &project("The quay", &[]));
        let web = s.serve(&[]);
        let mut client = s.client();
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Your work");
        client.follow("The quay");
        client.shows(offered);
        client.back();
        client.shows("Your work");
        hold_the_next_answer(&mut client, "GET");
        client.follow("Route planner");
        client.eval("asked");
        client.until(&format!("{SHAPE}.length > 0"));
        for told in ["Start a session", "Agent sessions are off"] {
            assert!(!client.text().contains(told), "{told:?} in {}", client.text());
        }
        client.eval("release()");
        client.shows("Opening words.");
        client.shows(offered);
    }
}

#[track_caller]
fn reads_well(client: &mut Client, scheme: &str, state: &str) {
    for width in [1440, 760] {
        client.resize(width, 900);
        let audit = client.audit();
        assert_eq!(undecided(&audit), json!([]), "{state}, in {scheme} at {width}");
        assert_eq!(broken(&audit), json!([]), "{state}, in {scheme} at {width}");
        let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
        assert_eq!(client.eval(overflow), 0, "{state}, in {scheme} at {width}");
    }
}

#[test]
fn ac142e_the_shape_and_the_line_read_in_light_and_dark_wide_and_at_760_pixels() {
    let s = store();
    s.write(ROUTE, &route("Opening words.\n"));
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows("Your work");
        for (link, shows) in [("Projects 1", "Active"), ("Route planner", "Opening words."), ("Today", "Nothing is late")] {
            client.resize(1440, 900);
            hold_the_next_answer(&mut client, "GET");
            client.follow(link);
            client.eval("asked");
            client.until(&format!("{SHAPE}.length > 0"));
            reads_well(&mut client, scheme, link);
            client.eval("release()");
            client.shows(shows);
        }
        web.interrupt().ok();
        client.shows(STOPPED);
        is_a_yellow_line_over_the_screen(&mut client, STOPPED);
        reads_well(&mut client, scheme, "the day, stopped");
        for (back, shows) in [("a page", "Opening words."), ("a list", "Active")] {
            client.back();
            client.shows(shows);
            is_a_yellow_line_over_the_screen(&mut client, STOPPED);
            reads_well(&mut client, scheme, back);
        }
    }
}

fn unmarked(client: &mut Client, title: &str) {
    let marked: Vec<String> = client.leaves().windows(2).filter(|pair| pair[1] == JUST_CHANGED || pair[1] == NEW).map(|pair| pair[0].clone()).collect();
    assert!(!marked.contains(&title.to_owned()), "{title:?} is marked: {marked:?}");
}

#[track_caller]
fn moves(client: &mut Client, title: &str, day: &str) {
    client.open_menu_of(title);
    client.choose("menuitem", "Move the date…");
    client.click(day);
}

const GOALS: &str = "[...document.querySelectorAll('[role=\"tree\"][aria-label=\"Your work\"] [role=\"treeitem\"][aria-level=\"1\"]')]
    .map((at) => document.getElementById(at.getAttribute('aria-labelledby').split(' ')[0]).textContent.trim()).slice(0, 2).join(', ')";

#[test]
fn ac143i_a_change_shows_at_once_in_its_groups_and_the_side_bar_unmarked_and_marked_in_another_window() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    let goal = |title: &str, due: &str| page(title, "goal", "active", "2026-12-01", &[("due", due)]);
    s.write("goals/sail.md", &goal("Sail far", "2026-12-05"));
    s.write("goals/rest.md", &goal("Rest better", "2026-12-06"));
    s.write(ROUTE, &project("Route planner", &[("due", "2026-12-04"), ("next", "Ask")]));
    s.commit_all_past_the_gate("store: 3 files");
    let s = s.with_dstask();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Rest better");
    client.until(&format!("{GOALS} === 'Sail far, Rest better'"));
    client.eval("globalThis.neverReloaded = true");
    let mut other = s.client();
    other.open_let_in_as(&mut client, web.origin());
    other.shows("Sail far");

    moves(&mut client, "Sail far", "In two weeks");
    client.shows("Moved to 23 December");
    let late = rows(&mut client, "Late");
    assert_eq!(late, ["Route planner | Next: Ask | 5 days late", "Rest better | No live work serves it | 3 days late"]);
    client.until(&format!("{GOALS} === 'Rest better, Sail far'"));
    other.gone("4 days late");
    other.shows("Due 23 December");
    assert_eq!(blocks(&mut other, JUST_CHANGED), ["Sail far No live work serves it Due 23 December"], "and in another window it is marked");

    s.write("goals/rest.md", &goal("Rest better", "2026-12-07"));
    client.shows("2 days late");
    assert_eq!(blocks(&mut client, JUST_CHANGED), ["Rest better No live work serves it 2 days late"], "what another program wrote is marked");
    assert!(!client.text().contains("goals/sail.md"), "{}", client.text());
    unmarked(&mut client, "Sail far");

    moves(&mut client, "Route planner", "In a week");
    client.shows("Moved to 16 December");
    unmarked(&mut client, "Route planner");
    assert_eq!(blocks(&mut client, JUST_CHANGED), ["Rest better No live work serves it 2 days late"], "a mark stays past one's own change");
    client.follow("Route planner");
    client.shows("Due 16 December");
    other.goto(&format!("{}/{ROUTE}", web.origin()));
    other.shows("Due 16 December");
    client.choose("button", "Active");
    client.choose("menuitemradio", "Blocked");
    client.shows("“Route planner” is now blocked");
    other.shows(BEFORE);
    assert_eq!(blocks(&mut other, CHANGED), ["Blocked"]);
    s.write(ROUTE, &s.read(ROUTE).replace("next: Ask", "next: Ask again"));
    client.shows("Ask again");
    assert_eq!(highlighted(&mut client), json!(["Ask again"]));
    client.back();
    client.shows(TODAY);
    unmarked(&mut client, "Route planner");
    client.until(&format!("{GOALS} === 'Rest better, Sail far'"));
    never_reloaded(&mut client);
}

#[test]
fn ac143i_a_change_shows_in_its_own_window_before_any_news_of_the_store_comes() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    let goal = |title: &str, due: &str| page(title, "goal", "active", "2026-12-01", &[("due", due)]);
    s.write("goals/sail.md", &goal("Sail far", "2026-12-05"));
    s.write("goals/rest.md", &goal("Rest better", "2026-12-06"));
    s.write(ROUTE, &project("Route planner", &[]));
    s.commit_all_past_the_gate("store: 3 files");
    let s = s.with_dstask();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Rest better");
    client.hold_answers("/api/changes?since=*");
    client.goto(web.origin());
    client.until(&format!("{GOALS} === 'Sail far, Rest better'"));
    moves(&mut client, "Sail far", "In two weeks");
    client.shows("Moved to 23 December");
    client.until(&format!("{GOALS} === 'Rest better, Sail far'"));
    assert_eq!(rows(&mut client, "Late"), ["Rest better | No live work serves it | 3 days late"]);
    client.goto(&format!("{}/{ROUTE}", web.origin()));
    client.choose("button", "Active");
    client.choose("menuitemradio", "Blocked");
    client.shows("“Route planner” is now blocked");
    client.until("[...document.querySelectorAll('main header button')].some((at) => at.textContent.trim() === 'Blocked')");
}

#[test]
fn ac161b_a_row_another_program_writes_while_the_app_saves_another_is_marked() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    let goal = |title: &str, due: &str| page(title, "goal", "active", "2026-12-01", &[("due", due)]);
    s.write("goals/sail.md", &goal("Sail far", "2026-12-05"));
    s.write("goals/rest.md", &goal("Rest better", "2026-12-06"));
    s.commit_all_past_the_gate("store: 2 files");
    let s = s.with_dstask().with_git_that_lets_others_write();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("3 days late");
    s.others_write_during_the_next_commit("sed -i s/2026-12-06/2026-12-07/ goals/rest.md");
    moves(&mut client, "Sail far", "In two weeks");
    client.shows("Moved to 23 December");
    client.shows("2 days late");
    client.shows(JUST_CHANGED);
    let marked = blocks(&mut client, JUST_CHANGED);
    assert!(marked.contains(&"Rest better No live work serves it 2 days late".to_owned()), "{marked:?}");
}
