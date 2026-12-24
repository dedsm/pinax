use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Heard, Sandbox, Serving};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const CHANGED: &str = "Changed just now";

const REMOVED: &str = "Removed just now";

const READ: &str = "Mark as read";

const SHOW: &str = "Show it";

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

const BLOCKS: &str = "(says) => {
    const leaves = (at) => {
        const walker = document.createTreeWalker(at, NodeFilter.SHOW_TEXT);
        const found = [];
        while (walker.nextNode()) {
            const text = walker.currentNode.textContent.trim();
            if (text && walker.currentNode.parentElement.checkVisibility()) found.push([walker.currentNode, text]);
        }
        return found;
    };
    return leaves(document.body).filter(([, text]) => text === says).map(([mark]) => {
        let block = mark.parentElement.closest('li, tr') ?? mark.parentElement;
        const words = () => leaves(block).filter(([node]) => node !== mark).map(([, text]) => text).join(' ');
        while (!words() && block !== document.body) block = block.parentElement;
        return words();
    });
}";

fn blocks(client: &mut Client, says: &str) -> Vec<String> {
    let found = client.eval(&format!("({BLOCKS})({says:?})"));
    found.as_array().expect("a list").iter().map(|text| text.as_str().expect("a text").to_owned()).collect()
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
fn marked_as_read(client: &mut Client) {
    client.click(READ);
    client.gone("just now");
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
    client.shows("Nothing here");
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
        client.shows(CHANGED);
        assert_eq!(blocks(&mut client, CHANGED), [block]);
        assert_eq!(highlighted(&mut client), json!(sentence.split('|').collect::<Vec<_>>()));
        let before = told(&mut client);
        client.click(CHANGED);
        let after = told(&mut client);
        let more = after.len() - before.len();
        assert_eq!((more, after.contains(was)), (was.len() + 1, true), "{was:?} is shown on request:\n{after}");
        marked_as_read(&mut client);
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
    assert_eq!(blocks(&mut client, CHANGED), ["Between the two.", "Next"]);
    let before = client.leaves();
    for nth in 0..2 {
        open(&mut client, CHANGED, nth);
        assert_eq!(client.leaves(), before, "an added block has nothing before it to show");
    }
    marked_as_read(&mut client);

    s.write(ROUTE, &route(&added.replace("Between the two.\n\n", "").replace("| South | 3 |\n", "")));
    client.shows(REMOVED);
    assert_eq!(blocks(&mut client, REMOVED).len(), 2);
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    let text = told(&mut client);
    assert!(!text.contains("Between the two.") && !text.contains("South"), "{text}");
    let places: Vec<usize> = text.match_indices(REMOVED).map(|(at, _)| at).collect();
    let at = |words: &str| text.find(words).unwrap_or_else(|| panic!("no {words:?} in {text}"));
    let order = [at("Three is here."), places[0], at("The plan"), at("North"), places[1], at("Last words.")];
    assert!(order.is_sorted(), "each line stands where its block was: {text}");
    open(&mut client, REMOVED, 0);
    client.shows("Between the two.");
    assert!(!client.leaves().contains(&"South".to_owned()), "the first line shows its own block");
    open(&mut client, REMOVED, 1);
    client.shows("South");
    marked_as_read(&mut client);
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
    assert_eq!(blocks(&mut client, CHANGED).len(), 2, "{}", client.text());
    client.click("Mark as read");
    client.gone(CHANGED);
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
        client.shows(CHANGED);
        assert_eq!(blocks(&mut client, CHANGED), [block], "{from:?} to {to:?}");
        if let Some(fresh) = fresh {
            assert_eq!(highlighted(&mut client), json!([fresh]), "{from:?} to {to:?}");
        }
        assert!(!client.text().contains(REMOVED), "{}", client.text());
        marked_as_read(&mut client);
    }
    client.shows("1 of 2 reached");
    s.write(ROUTE, &page.replace("### Take Sam — 2026-12-08\n\nSam knows.\n\n", ""));
    client.shows(REMOVED);
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    open(&mut client, REMOVED, 0);
    client.shows("Sam knows.");
    marked_as_read(&mut client);
    s.write("log.md", "# Log\n\n- 2026-12-08 — sailed [[route]]\n");
    client.shows("sailed");
    assert_eq!(blocks(&mut client, CHANGED), ["8 December sailed Route planner"]);
    never_reloaded(&mut client);

    let older: String = (1..=7).map(|n| format!("\n### Choice {n} — 2026-11-0{n}\n")).collect();
    let page = page.replace("## Decisions\n", &format!("## Decisions\n{older}"));
    s.write(ROUTE, &page);
    client.goto(&format!("{}/{ROUTE}", web.origin()));
    client.shows("Show 5 more");
    s.write(ROUTE, &page.replace("\n### Choice 1 — 2026-11-01\n", ""));
    client.shows(REMOVED);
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
            picks(client).into_iter().filter(|row| row.split(" | ").any(|leaf| leaf == CHANGED || leaf == NEW)).collect();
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
    assert!(!text.contains(REMOVED) && !text.contains("projects/o1.md"), "{text}");
    client.click(READ);
    client.gone(CHANGED);
    assert_eq!((picks(&mut client).len(), marked(&mut client).len()), (3, 0));

    s.write("projects/o3.md", &project("Sign the form", &[("due", "2026-12-07"), ("next", "Find a pen")]));
    client.shows(CHANGED);
    client.follow("Sign the form");
    client.shows("Find a pen");
    client.gone(CHANGED);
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
    client.shows(CHANGED);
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
        client.eval(&format!("window.scrollBy(0, ({TOP})({middle:?}) - 300)"));
        let before = client.eval(&format!("({TOP})({middle:?})"));
        body.insert(at, new.to_owned());
        s.write(ROUTE, &route(&body.join("\n\n")));
        client.shows(SHOW);
        assert_eq!(client.eval(&format!("({TOP})({middle:?})")), before, "{new} moved what is read");
        assert_eq!(client.eval(&format!("({TOP})({new:?}) > innerHeight || ({TOP})({new:?}) < 0")), true);
        assert!(client.text().contains(ROUTE), "the line names the page: {}", client.text());
        client.click(SHOW);
        assert_eq!(client.eval(&format!("({IN_VIEW})({new:?})")), true, "{new} is brought into view");
        client.gone(SHOW);
        assert!(blocks(&mut client, CHANGED).contains(&new.to_owned()));
    }
    client.eval("window.scrollTo(0, 0)");
    body[0] = "The first is seen as it changes.".to_owned();
    s.write(ROUTE, &route(&body.join("\n\n")));
    client.shows("The first is seen as it changes.");
    assert!(!client.leaves().contains(&SHOW.to_owned()), "what is in view needs no line");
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
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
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
            if (given?.method !== method || !/^.api.(day|page)/.test(at)) return answer;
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
    s.write(ROUTE, &route("One.\n\nTwo.\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web, ROUTE, "Two.");
    s.write(ROUTE, &route("One more.\n\nTwo.\n"));
    client.shows(CHANGED);
    hold_the_next_answer(&mut client, "POST");
    s.write(ROUTE, &route("One more.\n\nTwo more.\n"));
    client.eval("asked");
    client.click(READ);
    client.gone(CHANGED);
    client.eval(RELEASE);
    client.shows("Two more.");
    assert_eq!(blocks(&mut client, CHANGED), ["Two more."]);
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
    assert!(!told(&mut client).contains(CHANGED), "{}", client.text());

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
    assert!(!told(&mut client).contains(CHANGED), "{}", client.text());
    client.eval(RELEASE);
    assert!(!told(&mut client).contains(CHANGED), "{}", client.text());
    client.shows("Next: Send");
}

fn unlocked_store() -> (Sandbox, String) {
    let s = Sandbox::new().at(NOW).with_dstask();
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    let due = project("Renew the lease", &[("due", "2026-12-05")]) + "\nWith the landlord.\n";
    std::fs::write(origin.join("projects/open.md"), due).expect("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
    let (from, to) = (origin.to_str().expect("UTF-8").to_owned(), s.store());
    s.git_in(s.root(), &["clone", "-q", &from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let key = s.origin_key().to_str().expect("UTF-8").to_owned();
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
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
    client.shows("Locked store");
    holds_nothing_of_the_store(&mut client);
    assert!(client.text().contains("pinax encrypt --unlock"), "{}", client.text());
    client.back();
    client.shows("Locked store");
    holds_nothing_of_the_store(&mut client);
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows("Renew the lease");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Locked store");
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
    client.shows("Locked store");
    client.eval(RELEASE);
    client.back();
    client.shows("Locked store");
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
    client.shows("Locked store");
    client.eval(RELEASE);
    holds_nothing_of_the_store(&mut client);
}

const UNLOCKING: &str = "Another command is unlocking the store. This page opens when it is done.";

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
    client.shows("Locked store");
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

const STILL: &str =
    "another command is still unlocking this store (waited 120 s): let it finish, then run this again";

const PASS_THE_BOUND: &str = "((locked) => {
    const real = globalThis.fetch;
    const waiting = new Set();
    globalThis.fetch = (at, given) => {
        const answer = real(at, given);
        if (at.startsWith('/api/changes')) return answer;
        return new Promise((done, failed) => {
            const pass = () => done(new Response(JSON.stringify({ locked })));
            waiting.add(pass);
            answer.finally(() => waiting.delete(pass)).then(done, failed);
        });
    };
    globalThis.isWaiting = () => waiting.size > 0;
    globalThis.passTheBound = () => waiting.forEach((pass) => pass());
})";

#[test]
fn ac133b_the_browser_told_the_wait_passed_its_bound_shows_the_locked_page_with_that_message() {
    let (s, _) = unlocked_store();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Renew the lease");
    client.eval(&format!("({PASS_THE_BOUND})({STILL:?})"));
    let lock = s.hold_unlock_lock(&s.store());
    s.write(ROUTE, &route("Opening words.\n"));
    client.shows(UNLOCKING);
    client.until("isWaiting()");
    client.eval("passTheBound()");
    client.shows(STILL);
    client.shows("Locked store");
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
        client.shows(CHANGED);
        s.write("projects/hub.md", &(project("The hub", &[]) + &format!("\nIn {scheme}.\n")));
        client.shows("projects/hub.md");
        fits(&mut client, scheme);
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.shows("Last words.");
        let body = body.replace("with `a name`", "with [[nowhere]] and `another`").replace("| South | 3 |\n", "");
        s.write(ROUTE, &route(&body.replace("- First\n", "").replace("| North | 12 |", "| North | [[hub]] |")));
        client.shows(REMOVED);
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
