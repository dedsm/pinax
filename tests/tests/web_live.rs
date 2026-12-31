use std::fs;

use pinax_spec::closed::{
    BRAIN_LOCKED, NOT_ITS_PASSWORD, OPEN_IT, OPENED_ELSEWHERE, PAGE, SECRET, locked_with_a_key_file,
    locked_with_a_password,
};
use pinax_spec::first_start::{IS_OPEN, NONE_YET, is_kept_from_every_answer};
use pinax_spec::reading::{SHAPES, blocks, never_says, reads_well, shows_a_block};
use pinax_spec::typed::{OWN, PASSWORD};
use pinax_spec::waiting::{Reading, field, items, leaves, page_text, script, text_of, texts};
use pinax_spec::walking::{NOBODY_ANSWERS, interrupted, step, step_that_complains, step_to_nothing};
use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Heard, RECIPIENTS, Sandbox, Serving};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const JUST_CHANGED: &str = "Changed just now";

const JUST_REMOVED: &str = "Removed just now";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const BEFORE: &str = "What it said before";

const NEW: &str = "New";

const READ: &str = "Mark as read";

const SHOW: &str = "Show it";

const SHOW_ME: &str = "Show me";

const ROUTE: &str = "projects/route.md";

const SHUT: &str = "Your store is locked";

const WRONG: &str = "ten herons";

const NO_TITLE: &str = "There is no page here";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

fn route(body: &str) -> String {
    project("Route planner", &[]) + "\n" + body
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
    client.does("globalThis.neverReloaded = true");
}

#[track_caller]
fn never_reloaded(client: &mut Client) {
    client.has(script("globalThis.neverReloaded === true").called("the page was loaded again"), true);
}

fn highlighted() -> Reading<Vec<String>> {
    texts(
        "[...document.querySelectorAll('mark')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())",
    )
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
    client.does(&format!("({OPEN})({says:?}, {nth})"));
}

fn told() -> Reading<String> {
    leaves().map(|leaves| leaves.join(" "))
}

fn how_many(says: &str) -> Reading<usize> {
    blocks(says).map(|found| found.len())
}

#[track_caller]
fn left_and_opened_again(client: &mut Client, shows: &str) {
    client.follow("Pinax");
    client.shows(TODAY);
    client.back();
    for says in [CHANGED, ADDED, REMOVED, NEW] {
        client.has_by_then(shows, blocks(says).called(says), Vec::<String>::new());
    }
    client.has_by_then(shows, highlighted(), Vec::<String>::new());
}

fn rows(named: &str) -> Reading<Vec<String>> {
    items(named).map(|rows| rows.iter().map(|leaves| leaves.join(" | ")).collect())
}

fn tells_changes(heard: &Heard, path: &str) -> bool {
    heard.status == 200 && heard.body.contains(path)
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

const BODY: &str = "One is here. Two is here. Three is here.

## The plan

- First
- Second
  - Inside

| Port | Boats |
| --- | --- |
| North | 12 |
| East | 7 |
| South | 3 |

Kept at [[hub]] with `a name`.

Last words.
";

fn read_as_it_stands(next: &str) -> String {
    let list: String = (1..=15).map(|n| format!("- Item {n}\n")).collect();
    let fields = [("tags", "[sea]"), ("due", "2026-12-20"), ("next", next)];
    project("Route planner", &fields) + KNOWN + &list + "\n" + BODY
}

struct Written<'s> {
    s: &'s Sandbox,
    text: String,
}

impl Written<'_> {
    #[track_caller]
    fn change(&mut self, parts: &[(&str, &str)]) {
        for (from, to) in parts {
            assert!(self.text.contains(from), "{from:?}");
            self.text = self.text.replacen(from, to, 1);
        }
        self.s.write(ROUTE, &self.text);
    }
}

#[track_caller]
fn shows_what_it_was(client: &mut Client, nth: usize, was: &str) {
    let before = client.waits_for(told(), "with its offer", |text| text.matches(BEFORE).count() > nth);
    open(client, BEFORE, nth);
    client.waits_for(told(), &format!("longer by {was:?}, shown on request"), |after| {
        after.len() == before.len() + was.len() + 1 && after.contains(was)
    });
}

#[track_caller]
fn fits(client: &mut Client, scheme: &str) {
    let audit = client.audit();
    assert_eq!((&audit["violations"], &audit["incomplete"]), (&json!([]), &json!([])), "in {scheme}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    client.has(script(overflow).called(format!("in {scheme}")), 0);
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac122a_ac122b_ac138i_what_changed_on_a_page_is_marked_where_it_stands_and_what_it_was_is_shown_on_request() {
    let s = store();
    let mut page = Written { s: &s, text: read_as_it_stands("Call the bank") };
    page.change(&[]);
    s.write("projects/hub.md", &project("The hub", &[]));
    s.write("projects/still.md", &project("Standing still", &[]));
    s.write("projects/other.md", &project("Another one", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page with no news has no mark", |client| {
        client.open(web.address());
        client.shows(TODAY);
        at(client, &web, ROUTE, "0 of 2 reached");
        for says in [CHANGED, ADDED, REMOVED] {
            client.has_by_then("Last words.", blocks(says).called(says), Vec::<String>::new());
        }
    });
    step(client, "the message names what changed, holds none of its text, and the same bytes send nothing", |client| {
        the_message_names_what_changed_alone(client, &s);
    });
    step(
        client,
        "each block that changed is marked, its sentence highlighted, and what it was shown on request",
        |client| {
            page.change(&[
                ("Two is here.", "Two went away."),
                ("The plan", "The plan of today"),
                ("- Second", "- The second"),
                ("| North | 12 |", "| North | 14 |"),
            ]);
            shows_a_block(client, CHANGED);
            let now =
                ["One is here. Two went away. Three is here.", "The plan of today", "The second Inside", "North 14"];
            client.has(blocks(CHANGED), now);
            client.has(highlighted(), ["Two went away.", "The plan of today", "The second", "14"]);
            for (nth, was) in
                ["One is here. Two is here. Three is here.", "The plan", "Second", "North 12"].iter().enumerate()
            {
                shows_what_it_was(client, nth, was);
            }
            never_says(client, "Two went away.", &[REMOVED]);
            left_and_opened_again(client, "Last words.");
        },
    );
    step(client, "what a page is read as is marked where it stands", |client| {
        page.change(&[
            ("- [ ] 2026-12-20 — Off", "- [x] 2026-12-20 — Off"),
            ("Back again", "Home again"),
            ("It is near.", "It is near. It is calm."),
            ("status: active", "status: blocked"),
            ("due: 2026-12-20", "due: 2026-12-04"),
            ("tags: [sea]", "tags: [sea, land]"),
            ("- Item 14\n", "- The last but one\n"),
            ("One is here. Two went away. Three is here.", "One has gone. Two went away. Three has too."),
        ]);
        shows_a_block(client, CHANGED);
        client.has(
            blocks(CHANGED),
            [
                "Blocked",
                "5 days late",
                "Off we go 20 December Reopen",
                "Home again 30 December Reached",
                "Go by sea 2 December It is near. It is calm.",
                "The last but one",
                "One has gone. Two went away. Three has too.",
                "sea, land",
            ],
        );
        client.has(
            highlighted(),
            [
                "Blocked",
                "5 days late",
                "Home again",
                "It is calm.",
                "The last but one",
                "One has gone.",
                "Three has too.",
                "sea, land",
            ],
        );
        shows_what_it_was(client, 6, "One is here. Two went away. Three is here.");
        never_says(client, "1 of 2 reached", &[REMOVED]);
        left_and_opened_again(client, "1 of 2 reached");
    });
    step(client, "a decision of another day is marked whole", |client| {
        page.change(&[("### Go by sea — 2026-12-02", "### Go by sea — 2026-12-03")]);
        shows_a_block(client, CHANGED);
        client.has(blocks(CHANGED), ["Go by sea 3 December It is near. It is calm."]);
        never_says(client, "It is calm.", &[REMOVED]);
        left_and_opened_again(client, "1 of 2 reached");
    });
    step(client, "what is added is marked, with nothing before it to show", |client| {
        page.change(&[
            ("### Go by sea", "### Take Sam — 2026-12-08\n\nSam knows.\n\n### Go by sea"),
            ("## The plan", "Between the two.\n\n## The plan"),
            ("- First\n", "- First\n- Next\n"),
        ]);
        client.shows("Between the two.");
        client.has(blocks(ADDED), ["Take Sam 8 December Sam knows.", "Between the two.", "Next"]);
        client.has_by_then("Between the two.", blocks(CHANGED), Vec::<String>::new());
        let before = client.waits_for(leaves(), "with its three marks", |leaves| {
            leaves.iter().filter(|leaf| *leaf == ADDED).count() == 3
        });
        for nth in 0..3 {
            open(client, ADDED, nth);
            client.stands_still();
            #[expect(
                clippy::disallowed_methods,
                reason = "a click shows what a block was at once, and the page is still"
            )]
            let after = client.leaves();
            assert_eq!(after, before, "an added block has nothing before it to show");
        }
        never_says(client, "Between the two.", &[REMOVED]);
        left_and_opened_again(client, "Last words.");
    });
    step(client, "what is removed leaves a line where it was, which shows it", |client| {
        page.change(&[
            ("### Take Sam — 2026-12-08\n\nSam knows.\n\n", ""),
            ("Between the two.\n\n", ""),
            ("| South | 3 |\n", ""),
        ]);
        shows_a_block(client, REMOVED);
        client.has(how_many(REMOVED), 3);
        client.has_by_then(REMOVED, blocks(CHANGED), Vec::<String>::new());
        let was = ["Sam knows.", "Between the two.", "South"];
        let text =
            client.waits_for(told(), &format!("without {was:?}"), |text| !was.iter().any(|gone| text.contains(gone)));
        let (sheet, _) = text.split_once(" Details ").expect("what stands beside the sheet");
        let places: Vec<usize> = sheet.match_indices(REMOVED).map(|(at, _)| at).collect();
        let at = |words: &str| sheet.rfind(words).unwrap_or_else(|| panic!("no {words:?} in {text}"));
        let order = [
            places[0],
            at("Three has too."),
            places[1],
            at("The plan of today"),
            at("North"),
            places[2],
            at("Last words."),
        ];
        assert!(order.is_sorted(), "each line stands where its block was: {text}");
        for nth in 0..3 {
            open(client, BEFORE, nth);
            client.shows(was[nth]);
            let others = &was[nth + 1..];
            client.waits_for(leaves(), &format!("its own, with none of {others:?}"), |leaves| {
                !others.iter().any(|other| leaves.contains(&(*other).to_owned()))
            });
        }
        left_and_opened_again(client, "Last words.");
        client.waits_for(told(), "without what was removed", |text| {
            !text.contains("Between the two.") && !text.contains("South")
        });
    });
    step(client, "what stands around the text is marked too, and a mark outlives the next change", |client| {
        page.change(&[("next: Call the bank", "next: Call the harbour")]);
        client.shows("Call the harbour");
        client.has(highlighted(), ["Call the harbour"]);
        s.write("projects/child.md", &project("Child", &[("parent", "[[route]]")]));
        client.shows("Mentioned in");
        for says in [CHANGED, ADDED] {
            client.has(how_many(says), 1);
        }
        left_and_opened_again(client, "Mentioned in");
    });
    step(client, "every sort of mark, with links and code in it, reads in light at 700 pixels", |client| {
        page.change(&[
            ("with `a name`", "with [[nowhere]] and `another`"),
            ("| East | 7 |\n", ""),
            ("- First\n", ""),
            ("| North | 14 |", "| North | [[hub]] |"),
        ]);
        shows_a_block(client, REMOVED);
        client.resize(700, 800);
        client.does("document.querySelectorAll('summary').forEach((at) => at.click())");
        fits(client, "light");
        client.resize(1279, 800);
    });
    step(client, "a line of the log is new in the history", |client| {
        left_and_opened_again(client, "Last words.");
        s.write("log.md", "# Log\n\n- 2026-12-08 — sailed [[route]]\n");
        client.shows("sailed");
        client.has(blocks(NEW), ["8 December sailed Route planner"]);
        never_reloaded(client);
    });
    step(client, "a decision removed from those behind Show more is told too", |client| {
        let older: String = (1..=7).map(|n| format!("\n### Choice {n} — 2026-11-0{n}\n")).collect();
        page.change(&[("## Decisions\n", &format!("## Decisions\n{older}"))]);
        at(client, &web, ROUTE, "Show 4 more");
        page.change(&[("\n### Choice 1 — 2026-11-01\n", "")]);
        shows_a_block(client, REMOVED);
    });
}

#[track_caller]
fn the_message_names_what_changed_alone(client: &mut Client, s: &Sandbox) {
    let already = client.traffic().len();
    let same = s.read("projects/still.md");
    s.write("projects/still.md", &same);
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
    never_says(client, "projects/other.md", &["projects/still.md"]);
    s.write("projects/third.md", &project("A third", &[]));
    client.shows("projects/third.md");
    let one = client.traffic().len() - already - heard.len();
    assert_eq!(heard.len(), one, "the write of the same bytes was answered as a change is: {heard:?}");
    for message in messages {
        assert_eq!(client.request(&message.method, &message.url, &[]).expect("an answer").status, 403, "with no token");
    }
}

#[test]
fn ac122a_ac142c_ac146g_a_change_by_an_editor_another_pinax_or_git_reaches_the_open_page_and_a_file_that_is_no_page() {
    let s = Sandbox::new().at(NOW);
    s.crypt_store();
    s.write(ROUTE, &route("Written first.\n"));
    s.commit_on("2026-12-01", "first");
    s.write(ROUTE, &route("Written second.\n"));
    s.commit_on("2026-12-02", "second");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the page as it was committed last", |client| {
        client.open(web.address());
        client.shows(TODAY);
        at(client, &web, ROUTE, "Written second.");
    });
    step_that_complains(client, "git takes a commit back: it removes the page, then writes it", &["404"], |client| {
        s.git(&["reset", "-q", "--hard", "HEAD~1"]).ok();
        client.shows("Written first.");
        never_reloaded(client);
    });
    step(client, "an editor writes", |client| {
        at(client, &web, ROUTE, "Written first.");
        s.write(ROUTE, &route("Written by an editor.\n"));
        client.shows("Written by an editor.");
    });
    step(client, "an editor writes beside it and moves that over", |client| {
        s.commit_on("2026-12-03", "third");
        let beside = s.store().join("projects/.route.md.swp");
        std::fs::write(&beside, route("Written beside and moved over.\n")).expect("a file beside");
        std::fs::rename(&beside, s.store().join(ROUTE)).expect("moved over");
        client.shows("Written beside and moved over.");
    });
    step(client, "another pinax sets a field", |client| {
        s.pinax(&["set", "route", "next", "Call the harbour"]).ok();
        client.shows("Call the harbour");
    });
    step(client, "a page in a new folder links to it", |client| {
        std::fs::create_dir_all(s.store().join("goals/deep")).expect("a folder");
        let far = page("Sail far", "goal", "active", "2026-12-01", &[]) + "\nBy way of [[route]].\n";
        s.write("goals/deep/far.md", &far);
        client.shows("By way of Route planner.");
    });
    step_to_nothing(client, "the page is removed, and written again", |client| {
        std::fs::remove_file(s.store().join(ROUTE)).expect("a page removed");
        client.shows(NO_TITLE);
        s.write(ROUTE, &route("Written again.\n"));
        client.shows("Written again.");
        never_reloaded(client);
    });
    step(client, "a markdown file that is no page keeps its words, and is marked as read", |client| {
        let note = "raw/note.md";
        s.write(note, "One is here.\n\nTwo is here.\n");
        at(client, &web, note, "Two is here.");
        s.write(note, "One went away.\n");
        client.shows("One went away.");
        for says in [JUST_CHANGED, JUST_REMOVED] {
            client.has(how_many(says), 1);
        }
        for says in [CHANGED, REMOVED, BEFORE, "Changed since you last looked:"] {
            client.waits_for(leaves(), &format!("with no {says:?} but just now"), |leaves| {
                !leaves.iter().any(|leaf| leaf.starts_with(says) && !leaf.ends_with("just now"))
            });
        }
        client.click(READ);
        client.gone("just now");
        client.has(highlighted(), Vec::<String>::new());
    });
    step_to_nothing(client, "a path that holds a backquote is told apart from the words", |client| {
        at(client, &web, "projects/a%60b.md", NO_TITLE);
        let codes = "[...document.querySelectorAll('main code')].map((at) => at.textContent)";
        client.has(codes, json!(["projects/a`b.md"]));
    });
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
    client.does(&format!("({HOLD_THE_NEXT_ANSWER})({method:?})"));
}

const STOPPED: &str = "Pinax has stopped";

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
    client.has(script(&format!("({OVER_THE_SCREEN})({says:?})")).called("the line is over the screen"), true);
    client.waits_for(&format!("({GROUND_OF})({says:?})"), "yellow", |ground| {
        let [red, green, blue] = [0, 1, 2].map(|at| ground[at].as_f64().unwrap_or_default());
        red > green && green > blue + 20.0
    });
}

#[track_caller]
fn stopped_since(client: &mut Client, at: &str, shows: &str) {
    client.shows(STOPPED);
    let words = [&format!("as it was at {at}."), "Run pinax web again and open the address it prints.", shows];
    client.waits_for(page_text(), &format!("with {words:?}"), |text| words.iter().all(|words| text.contains(words)));
    is_a_yellow_line_over_the_screen(client, STOPPED);
}

fn picks() -> Reading<Vec<String>> {
    rows("Late")
}

fn is_marked(row: &str) -> bool {
    row.split(" | ").any(|leaf| leaf == JUST_CHANGED || leaf == NEW)
}

fn marked() -> Reading<Vec<String>> {
    picks().map(|rows| rows.into_iter().filter(|row| is_marked(row)).collect())
}

fn picks_and_marks() -> Reading<(usize, usize)> {
    picks().map(|rows| (rows.len(), rows.iter().filter(|row| is_marked(row)).count()))
}

#[track_caller]
fn offers_to_show_no_other(client: &mut Client) {
    client.waits_for(leaves(), &format!("with no {SHOW:?}"), |leaves| !leaves.contains(&SHOW.to_owned()));
}

#[track_caller]
fn offers_no_earlier_text(client: &mut Client, after: &str) {
    client.has_by_then(
        after,
        script("document.querySelectorAll('main summary').length").called("no earlier text is offered"),
        0,
    );
}

#[test]
fn ac122c_ac122d_ac137h_ac142b_on_the_day_a_row_new_or_read_differently_is_marked_until_read_or_left_and_the_run_s_end_is_said()
 {
    let s = store();
    let late = |title: &str, due: &str| project(title, &[("due", due)]);
    let pick = |title: &str, next: &str| project(title, &[("due", "2026-12-05"), ("next", next)]);
    s.write("projects/o1.md", &late("Renew the lease", "2026-12-05"));
    s.write("projects/o2.md", &late("Return the keys", "2026-12-06"));
    s.write("projects/o3.md", &late("Sign the form", "2026-12-07"));
    s.write("projects/d1.md", &late("Book the ferry", "2026-12-10"));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/hub.md", &project("The hub", &[]));
    s.write(ROUTE, &route("Opening words.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let new = "Book the train | New | 5 days late";

    step(client, "a new pick is marked, and one read differently beside it", |client| {
        client.open(web.address());
        client.shows("Sign the form");
        client.does("globalThis.neverReloaded = true");
        s.write("projects/o4.md", &late("Book the train", "2026-12-04"));
        client.shows("Book the train");
        client.has(marked(), [new]);
        s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06"), ("next", "Find them")]));
        client.shows("Next: Find them");
        let other = "Return the keys | Changed just now | Next: Find them | 3 days late";
        client.has(marked().called("a mark stays"), [new, other]);
        offers_no_earlier_text(client, "Next: Find them");
    });
    step(client, "a pick that is gone leaves no line", |client| {
        std::fs::remove_file(s.store().join("projects/o1.md")).expect("a page removed");
        client.gone("Renew the lease");
        client.has(picks_and_marks(), (3, 2));
        never_says(client, "Next: Find them", &[JUST_REMOVED, "projects/o1.md"]);
    });
    step(client, "marks are marked as read", |client| {
        client.click(READ);
        client.gone(JUST_CHANGED);
        client.has(picks_and_marks(), (3, 0));
    });
    step(client, "a screen that was left has no mark", |client| {
        s.write("projects/o3.md", &project("Sign the form", &[("due", "2026-12-07"), ("next", "Find a pen")]));
        client.shows(JUST_CHANGED);
        client.follow("Sign the form");
        client.shows("Find a pen");
        client.gone(JUST_CHANGED);
        client.back();
        client.has_by_then("Return the keys", marked().called("the screen was left"), Vec::<String>::new());
    });
    step(client, "a row that moves is marked in the group it is in now", |client| {
        client.has(rows("Soon"), ["Book the ferry | Due tomorrow"]);
        s.write("projects/d1.md", &late("Book the ferry", "2026-12-05"));
        client.shows(JUST_CHANGED);
        client.has(marked(), ["Book the ferry | Changed just now | 4 days late"]);
        client.has(rows("Soon"), Vec::<String>::new());
    });
    step(client, "a mark and a line read in light at 700 pixels", |client| {
        s.write("projects/hub.md", &(project("The hub", &[]) + "\nIn light.\n"));
        client.shows("projects/hub.md");
        client.resize(700, 800);
        fits(client, "light");
        client.resize(1279, 800);
    });
    step(client, "and in the lists, where a new row opens its page", |client| {
        s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("next", "Wait")]));
        s.write("projects/b2.md", &page("Sweep the yard", "project", "blocked", "2026-12-01", &[]));
        client.shows("Sweep the yard");
        client.shows("Next: Wait");
        client.has(
            rows("Waiting and blocked"),
            ["Paint the hall | Changed just now | Blocked | Next: Wait", "Sweep the yard | New | Blocked"],
        );
        offers_no_earlier_text(client, "Sweep the yard");
        client.follow("Sweep the yard");
        client.offers("heading", "Sweep the yard");
        client.has("location.pathname", "/projects/b2.md");
        client.back();
        client.shows("Sign the form");
        client.click(READ);
        client.gone("projects/hub.md");
    });
    step(client, "a change to a page it does not show moves nothing, and is a line that opens the page", |client| {
        let place = "JSON.stringify([...document.querySelectorAll('h1, li')].filter((at) => at.checkVisibility()).map((at) => at.getBoundingClientRect().top))";
        let rows = client
            .waits_for(picks(), "four, none marked", |rows| rows.len() == 4 && !rows.iter().any(|row| is_marked(row)));
        client.stands_still();
        #[expect(clippy::disallowed_methods, reason = "where all stands before the change, on a screen that is still")]
        let before = client.eval(place);
        s.write(ROUTE, &route("Opening words. More of them.\n"));
        client.has_by_then(ROUTE, script(place).called("nothing moves"), before);
        client.has(picks(), rows);
        client.has_by_then(ROUTE, blocks(JUST_CHANGED), Vec::<String>::new());
        client.click(SHOW);
        client.shows("Opening words. More of them.");
        client.has("location.pathname", "/projects/route.md");
        client.back();
        client.shows("Sign the form");
        offers_to_show_no_other(client);
    });
    step(client, "a mark read while a change is on its way stays read", |client| {
        s.write("projects/o1.md", &pick("Renew the lease", "Ask"));
        s.write("projects/o2.md", &pick("Return the keys", "Look"));
        client.shows("Next: Ask");
        client.shows("Next: Look");
        client.click(READ);
        client.gone(JUST_CHANGED);
        client.has(blocks(NEW), Vec::<String>::new());
        s.write("projects/o1.md", &pick("Renew the lease", "Sign"));
        client.shows(JUST_CHANGED);
        hold_the_next_answer(client, "POST");
        s.write("projects/o2.md", &pick("Return the keys", "Find them"));
        client.does("asked");
        client.click(READ);
        client.gone(JUST_CHANGED);
        client.does(RELEASE);
        client.shows("Next: Find them");
        client.has(blocks(JUST_CHANGED), ["Return the keys Next: Find them 4 days late"]);
        client.has_by_then(
            "Next: Find them",
            blocks(NEW).called("nor does a row new before it come back"),
            Vec::<String>::new(),
        );
        never_reloaded(client);
    });
    step(client, "a run that goes on says nothing of its end", |client| {
        client.clock_says("2026-12-09T14:32:00");
        client.reload();
        client.shows("Next: Sign");
        client.follow("Renew the lease");
        client.offers("heading", "Renew the lease");
        client.clock_says("2026-12-09T14:36:00");
        s.write(ROUTE, &route("Opening words. Even more of them.\n"));
        never_says(client, ROUTE, &[STOPPED]);
    });
    step_that_complains(
        client,
        "a line over the screen says since when the run has ended, and the screen stays",
        NOBODY_ANSWERS,
        |client| {
            client.clock_says("2026-12-09T14:40:00");
            interrupted(client, web);
            stopped_since(client, "14:40", "Sign");
            client.clock_says("2026-12-09T14:50:00");
            client.back();
            client.shows("Next: Sign");
            stopped_since(client, "14:32", "Next: Sign");
        },
    );
    let again = s.serve(&[]);
    step(client, "another run is followed anew", |client| {
        client.goto(again.address());
        client.shows("Next: Sign");
        s.write("projects/o1.md", &pick("Renew the lease", "Seal"));
        never_says(client, "Next: Seal", &[STOPPED]);
    });
}

fn long(says: &str) -> Vec<String> {
    (1..=80).map(|n| format!("{says} {n} is here.")).collect()
}

const FIRST: &str = "Renew the lease";

const TOP: &str =
    "(says) => Math.round([...document.querySelectorAll('main *')].findLast((at) => at.textContent.includes(says))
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

#[track_caller]
fn scrolled_to(client: &mut Client, middle: &str) -> Value {
    client.stands_still();
    client.does(&format!("window.scrollBy(0, ({TOP})({middle:?}) - 300)"));
    client.waits_for(&format!("({TOP})({middle:?})"), "300 pixels down the window", |top| {
        top.as_i64().is_some_and(|top| (299..=301).contains(&top))
    })
}

#[test]
fn ac122d_ac142b_a_change_out_of_view_moves_nothing_read_and_no_line_covers_what_is_read() {
    let s = store();
    s.write("pinax.toml", "[day]\npick_max = 20\n");
    for n in 10..30 {
        s.write(&format!("projects/o{n}.md"), &project(&format!("Errand {n}"), &[("due", "2026-12-05")]));
    }
    let (mut why, how) = (long("Paragraph"), long("Step").join("\n\n"));
    let sheet = |why: &[String]| route(&format!("## Why\n\n{}\n\n## How\n\n{how}\n", why.join("\n\n")));
    s.write(ROUTE, &sheet(&why));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let middle = "Paragraph 40 is here.";

    step(client, "a pick that changes out of view moves nothing, and a line offers to show it", |client| {
        client.open(web.address());
        client.shows("Errand 29");
        let before = scrolled_to(client, "Errand 20");
        s.write("projects/first.md", &project(FIRST, &[("due", "2026-12-01")]));
        client.shows(SHOW);
        client.has_by_then(
            "projects/first.md",
            script(&format!("({TOP})('Errand 20')")).called("a new first pick moved what is read"),
            before,
        );
        client.click(SHOW);
        client.has(&format!("({IN_VIEW})({FIRST:?})"), true);
        client.has(blocks(NEW), ["Renew the lease 8 days late"]);
        client.has("location.pathname", "/");
    });
    for (name, at_line, new) in [
        ("a change above what is read moves nothing, and a line shows it", 3, "Slipped in above."),
        ("a change below it neither", 75, "Slipped in below."),
    ] {
        step(client, name, |client| {
            if at_line == 3 {
                at(client, &web, ROUTE, "Paragraph 80 is here.");
            }
            left_and_opened_again(client, "Paragraph 80 is here.");
            let before = scrolled_to(client, middle);
            why.insert(at_line, new.to_owned());
            s.write(ROUTE, &sheet(&why));
            client.has_by_then(
                SHOW_ME,
                script(&format!("({TOP})({middle:?})")).called(format!("{new} moved what is read")),
                before,
            );
            client.has(&format!("({TOP})({new:?}) > innerHeight || ({TOP})({new:?}) < 0"), true);
            client.click(SHOW_ME);
            client.has(script(&format!("({IN_VIEW})({new:?})")).called(format!("{new} is brought into view")), true);
            client.has(blocks(ADDED), [new]);
        });
    }
    step(client, "a page's own change is told by its one line", |client| {
        client.does("window.scrollTo(0, 0)");
        why[0] = "The first is seen as it changes.".to_owned();
        s.write(ROUTE, &sheet(&why));
        client.shows("The first is seen as it changes.");
        offers_to_show_no_other(client);
        never_reloaded(client);
    });
    step(client, "the lines of many pages cover nothing of the end of the page", |client| {
        for nth in 0..8 {
            s.write(&format!("projects/other-{nth}.md"), &project(&format!("Other {nth}"), &[]));
        }
        client.shows("projects/other-7.md changed.");
        client.does("window.scrollTo(0, document.documentElement.scrollHeight)");
        let is_clear = format!(
            "(() => {{ const last = [...document.querySelectorAll('p')].find((at) => at.textContent === 'Step 80 is here.')
                const lines = [...document.querySelectorAll('button')].find((at) => at.textContent === {SHOW:?}).closest('[aria-live]')
                return last.getBoundingClientRect().bottom <= lines.getBoundingClientRect().top }})()"
        );
        client.has(script(&is_clear).called("the last paragraph is read above the lines"), true);
    });
    step_that_complains(
        client,
        "the line that the run has ended stays in view, and moves nothing read",
        NOBODY_ANSWERS,
        |client| {
            at(client, &web, ROUTE, "Step 80 is here.");
            let before = scrolled_to(client, middle);
            interrupted(client, web);
            client.shows(STOPPED);
            client.until("[...document.querySelectorAll('h2')].some((at) => at.textContent === 'Pinax has stopped' && at.getBoundingClientRect().top >= 0 && at.getBoundingClientRect().bottom <= innerHeight)");
            client.has_by_then(
                STOPPED,
                script(&format!("({TOP})({middle:?})")).called("the line moved what is read"),
                before,
            );
        },
    );
    for (name, width) in [
        ("far down a wide sheet it covers no part of the sections, and starts where the sheet does", 1440),
        ("and of a narrow one", 760),
    ] {
        step_that_complains(client, name, NOBODY_ANSWERS, |client| {
            let place = |of: &str| format!("document.querySelector('{of}').getBoundingClientRect()");
            let (line, bar) = (place("[aria-live] section"), place("nav[aria-label=\"Sections\"]"));
            client.resize(width, 900);
            client.does("scrollTo(0, 2000)");
            client.until(&format!("scrollY > 1000 && ({bar}.bottom <= 0 || {bar}.top >= {line}.bottom)"));
            client.does("document.querySelectorAll('nav[aria-label=\"Sections\"] a')[1].click()");
            client.until(&format!(
                "[...document.querySelectorAll('h2')].some((at) => at.textContent === 'How' && at.getBoundingClientRect().top >= {line}.bottom && at.getBoundingClientRect().top < innerHeight / 2)"
            ));
            client.does("scrollTo(0, 0)");
            client.until(&format!("{line}.left === {bar}.left"));
        });
    }
}

fn unlocked_store() -> (Sandbox, String) {
    let s = Sandbox::new().at(NOW);
    let due = project("Renew the lease", &[("due", "2026-12-05")]) + "\nWith the landlord.\n";
    let key = s.clone_unlocked(&[("projects/open.md", &due), OPENED_ELSEWHERE]);
    (s, key)
}

const EVERYWHERE: &str = "document.body.textContent";

const OF_THE_STORE: [&str; 4] = ["Renew", "landlord", "Changed", "projects/"];

#[track_caller]
fn holds_nothing_of_the_store(client: &mut Client) {
    client.waits_for(text_of(EVERYWHERE), &format!("without {OF_THE_STORE:?}"), |text| {
        !OF_THE_STORE.iter().any(|word| text.contains(word))
    });
}

#[track_caller]
fn brings_nothing_of_the_store(client: &mut Client) {
    #[expect(clippy::disallowed_methods, reason = "the answer held was let go and twenty frames drawn since")]
    let text = client.eval(EVERYWHERE).to_string();
    for word in OF_THE_STORE {
        assert!(!text.contains(word), "{word:?} in {text}");
    }
}

const UNLOCKING: &str = "Another command is unlocking it. This page opens by itself once it is unlocked.";

#[test]
fn ac122e_ac133b_ac142b_a_store_that_locks_takes_every_screen_away_and_its_unlock_brings_them_back() {
    let (s, key) = unlocked_store();
    let lock = || s.pinax(&["encrypt", "--lock"]).ok();
    let unlock = || s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    let none = Sandbox::new().at(NOW);
    let (web, absent) = (s.serve(&[]), none.serve(&[]));
    let client = &mut s.client();

    step_that_complains(
        client,
        "a run that ends over a screen of no store says so, and asks for no reload",
        NOBODY_ANSWERS,
        |client| {
            client.open(absent.address());
            client.shows(NONE_YET);
            interrupted(client, absent);
            client.shows(STOPPED);
            client.waits_for(page_text(), "of no store, asking for no reload", |text| {
                text.contains(NONE_YET) && !text.contains("reload this page")
            });
        },
    );
    step(client, "a page still loading when the store locks never shows what it read", |client| {
        client.open(web.address());
        client.shows("Renew the lease");
        client.does("globalThis.neverReloaded = true");
        hold_the_next_answer(client, "GET");
        client.follow("Renew the lease");
        client.does("asked");
        client.back();
        client.shows("Renew the lease");
        lock();
        client.shows(SHUT);
        holds_nothing_of_the_store(client);
        client.does(RELEASE);
        brings_nothing_of_the_store(client);
    });
    step(client, "an answer on its way when the store locks brings nothing back", |client| {
        unlock();
        client.shows("Renew the lease");
        hold_the_next_answer(client, "POST");
        lock();
        client.does("asked");
        client.follow("Renew the lease");
        client.shows(SHUT);
        client.does(RELEASE);
        client.back();
        client.shows(SHUT);
        client.gone("Renew the lease");
        holds_nothing_of_the_store(client);
    });
    step(client, "every screen gives way to the locked page, which says what to type", |client| {
        unlock();
        client.shows("Renew the lease");
        client.follow("Renew the lease");
        client.shows("With the landlord.");
        lock();
        client.shows(SHUT);
        holds_nothing_of_the_store(client);
        client.shows("pinax encrypt --unlock");
        client.back();
        client.shows(SHUT);
        holds_nothing_of_the_store(client);
    });
    step(client, "every screen waits for an unlock, and shows with no reload when it ends", |client| {
        unlock();
        client.shows("Renew the lease");
        client.follow("Renew the lease");
        client.shows("With the landlord.");
        let held = s.hold_unlock_lock(&s.store());
        s.write(ROUTE, &route("Opening words.\n"));
        client.shows(UNLOCKING);
        client.shows(SHUT);
        holds_nothing_of_the_store(client);
        client.back();
        client.shows(UNLOCKING);
        holds_nothing_of_the_store(client);
        drop(held);
        client.shows("Renew the lease");
        client.gone(UNLOCKING);
        client.follow("Renew the lease");
        client.shows("With the landlord.");
        client.back();
        client.shows(TODAY);
    });
    step(client, "the day locks again", |client| {
        std::fs::remove_file(s.store().join(ROUTE)).expect("the page no commit holds");
        lock();
        client.shows(SHUT);
        holds_nothing_of_the_store(client);
        client.shows("This page opens by itself once it is unlocked.");
        never_reloaded(client);
    });
    step_that_complains(
        client,
        "a locked store no longer followed does not say it opens by itself",
        NOBODY_ANSWERS,
        |client| {
            interrupted(client, web);
            client.shows(STOPPED);
            client.waits_for(page_text(), "of a locked store that opens by nothing", |text| {
                text.contains(SHUT) && !text.contains("opens by itself")
            });
        },
    );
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

#[track_caller]
fn as_it_stands(client: &mut Client, js: &str) -> Value {
    #[expect(
        clippy::disallowed_methods,
        reason = "the clock stands still, and what is there too soon or moves is the fault"
    )]
    let found = client.eval(js);
    found
}

#[track_caller]
fn waits_in_its_shape(client: &mut Client, screen: &str) -> Vec<Value> {
    client.time_passes(299);
    assert_eq!(as_it_stands(client, STANDS_IN), json!([]), "{screen}: nothing stands in for it before 300 ms");
    client.time_passes(1);
    client.until(&format!("{SHAPE}.length > 0"));
    client.time_passes(60_000);
    let parts = script(SHAPE).map(|parts| parts.as_array().cloned().unwrap_or_default());
    client.waits_for(parts, &format!("{screen}: a title and what is under it"), |shape| shape.len() > 4)
}

#[track_caller]
fn came_where_its_shape_was(client: &mut Client, screen: &str, shape: &[Value]) {
    client.until(&format!("{SHAPE}.length === 0"));
    let title = as_it_stands(client, TITLE);
    let [left, top, bottom] = [0, 1, 2].map(|at| title[at].as_i64().expect("a place"));
    let lies_there = |held: &Value| {
        let [x, y, height] = [0, 1, 3].map(|at| held[at].as_i64().expect("a place"));
        x == left && (top..=bottom).contains(&(y + height / 2))
    };
    assert!(shape.iter().any(lies_there), "{screen}: nothing of {shape:?} stood for {title}");
}

const OFF: &str = "Agent sessions are off";

const START: &str = "Start a session";

#[track_caller]
fn offers_no_session_yet(client: &mut Client) {
    client.until(&format!("{SHAPE}.length > 0"));
    #[expect(
        clippy::disallowed_methods,
        reason = "the page's shape is drawn, and its place for a session would be with it"
    )]
    let text = client.text();
    assert!(!text.contains(START) && !text.contains(OFF), "{text}");
}

fn of_two_pages(s: &Sandbox) {
    s.clean_store();
    s.write(ROUTE, &route("Opening words.\n"));
    s.write("projects/quay.md", &project("The quay", &[]));
}

#[track_caller]
fn each_shape_reads(client: &mut Client, shape: (&str, u32), session: &str) {
    for (name, link, shows) in [
        ("the shape of a list reads", "Projects 2", "Active"),
        ("the shape of a page, with no word of sessions yet", "Route planner", "Opening words."),
        ("the shape of the day", "Today", "Nothing is late"),
    ] {
        step(client, name, |client| {
            client.resize(1440, 900);
            hold_the_next_answer(client, "GET");
            client.follow(link);
            client.does("asked");
            client.until(&format!("{SHAPE}.length > 0"));
            offers_no_session_yet(client);
            client.resize(shape.1, 900);
            reads_well(client, link, shape);
            client.does("release()");
            client.shows(shows);
            if link == "Route planner" {
                client.shows(session);
            }
        });
    }
}

#[track_caller]
fn each_screen_reads_once_the_run_ended(client: &mut Client, web: Serving<'_>, shape: (&str, u32)) {
    step_that_complains(client, "the day, once the run ended", NOBODY_ANSWERS, |client| {
        interrupted(client, web);
        client.shows(STOPPED);
        stands_stopped(client, "the day, stopped", shape);
    });
    for (name, shows) in [("a page, once the run ended", "Opening words."), ("a list, once the run ended", "Active")] {
        step_that_complains(client, name, NOBODY_ANSWERS, |client| {
            client.back();
            client.shows(shows);
            stands_stopped(client, name, shape);
        });
    }
}

#[track_caller]
fn stands_stopped(client: &mut Client, screen: &str, shape: (&str, u32)) {
    is_a_yellow_line_over_the_screen(client, STOPPED);
    reads_well(client, screen, shape);
}

#[test]
fn ac142a_ac142b_ac142e_a_screen_not_there_within_300_ms_shows_its_shape_and_each_reads_in_light_wide() {
    let s = Sandbox::new().at(NOW);
    of_two_pages(&s);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let mut shapes = Vec::new();

    step(client, "the first load shows the day's shape after 300 ms, where the day then comes", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(TODAY);
        client.time_stands_still("2026-12-09T14:32:00");
        client.hold_answers("/api/day");
        client.reload();
        client.shows("Your work");
        let first = waits_in_its_shape(client, "the first load");
        client.let_answers_come();
        client.shows(TODAY);
        came_where_its_shape_was(client, "the first load", &first);
        shapes.push(first);
    });
    step(client, "a quick screen never shows its shape", |client| {
        client.follow("Projects 2");
        client.shows("Active");
        client.time_passes(1000);
        assert_eq!(as_it_stands(client, SHAPE), json!([]), "a quick screen never shows its shape");
        client.follow("The quay");
        client.shows(OFF);
    });
    for (name, link, before, shows) in [
        ("a list shows its shape, then comes", "Projects 2", OFF, "Active"),
        ("a page its own, with no word of sessions yet", "Route planner", "Active", "Opening words."),
        ("the day its own", "Today", "Opening words.", "Nothing is late"),
    ] {
        step(client, name, |client| {
            hold_the_next_answer(client, "GET");
            client.follow(link);
            client.does("asked");
            client.gone(before);
            let held = waits_in_its_shape(client, link);
            offers_no_session_yet(client);
            let columns = as_it_stands(client, COLUMNS);
            client.does("release()");
            client.shows(shows);
            client.until(&format!("{SHAPE}.length === 0"));
            assert_eq!(as_it_stands(client, COLUMNS), columns, "{link}: what is beside what");
            came_where_its_shape_was(client, link, &held);
            assert!(!shapes[1..].contains(&held), "{link} has the shape of another kind of screen");
            shapes.push(held);
        });
    }
    assert_eq!(shapes[3], shapes[0], "the day has one shape");
    step(client, "time goes on", |client| {
        client.time_goes_on();
    });
    each_shape_reads(client, shape, OFF);
    each_screen_reads_once_the_run_ended(client, web, shape);
}

#[test]
fn ac122b_ac142a_ac142e_marks_and_each_shape_and_the_line_read_in_dark_and_narrow_and_a_page_awaited_offers_no_session()
{
    let s = Sandbox::new().at(NOW).with_hc();
    of_two_pages(&s);
    let lease = |due: &str| project("Renew the lease", &[("due", due)]);
    s.write("projects/o1.md", &lease("2026-12-05"));
    s.write("projects/hub.md", &project("The hub", &[]));
    s.write(ROUTE, &route(BODY));
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the day, with a mark and a line, at 700 pixels", |client| {
        client.open_as(web.address(), shape.0, (700, 800));
        client.shows("Renew the lease");
        s.write("projects/o1.md", &lease("2026-12-04"));
        client.shows(JUST_CHANGED);
        s.write("projects/hub.md", &(project("The hub", &[]) + "\nIn dark.\n"));
        client.shows("projects/hub.md");
        fits(client, "dark");
    });
    step(client, "a page, with every sort of mark opened, links and code in it, at 700 pixels", |client| {
        at(client, &web, ROUTE, "Last words.");
        let body = BODY.replace("with `a name`", "with [[nowhere]] and `another`").replace("| South | 3 |\n", "");
        s.write(ROUTE, &route(&body.replace("- First\n", "").replace("| North | 12 |", "| North | [[hub]] |")));
        shows_a_block(client, REMOVED);
        client.does("document.querySelectorAll('summary').forEach((at) => at.click())");
        fits(client, "dark");
    });
    step(client, "with hc a page offers a session", |client| {
        for path in ["projects/o1.md", "projects/hub.md"] {
            std::fs::remove_file(s.store().join(path)).expect("a page removed");
        }
        s.write(ROUTE, &route("Opening words.\n"));
        client.resize(1440, 900);
        client.goto(web.origin());
        client.shows("Your work");
        client.follow("The quay");
        client.shows(START);
        client.back();
        client.shows("Your work");
    });
    each_shape_reads(client, shape, START);
    each_screen_reads_once_the_run_ended(client, web, shape);
}

#[track_caller]
fn unmarked(client: &mut Client, title: &str) {
    #[expect(clippy::disallowed_methods, reason = "a mark stays, and what each caller waited for came with it")]
    let leaves = client.leaves();
    let marked: Vec<String> = leaves
        .windows(2)
        .filter(|pair| pair[1] == JUST_CHANGED || pair[1] == NEW)
        .map(|pair| pair[0].clone())
        .collect();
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

fn goal(title: &str, due: &str) -> String {
    page(title, "goal", "active", "2026-12-01", &[("due", due)])
}

#[test]
fn ac143i_ac161b_a_change_shows_at_once_in_its_groups_and_the_side_bar_unmarked_and_marked_in_another_window() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.write("goals/sail.md", &goal("Sail far", "2026-12-05"));
    s.write("goals/rest.md", &goal("Rest better", "2026-12-06"));
    s.write(ROUTE, &project("Route planner", &[("due", "2026-12-04"), ("next", "Ask")]));
    s.commit_all_past_the_gate("store: 3 files");
    let s = s.with_git_that_lets_others_write();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let other = &mut s.client();
    let rest = "Rest better No live work serves it 2 days late";

    step(client, "two windows on the day", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Rest better");
        client.until(&format!("{GOALS} === 'Sail far, Rest better'"));
        client.does("globalThis.neverReloaded = true");
        other.open_let_in_as(client, web.origin());
        other.shows("Sail far");
    });
    step(client, "a date moved shows at once, in its groups and the side bar", |client| {
        moves(client, "Sail far", "In two weeks");
        client.shows("Moved to 23 December");
        client.has(
            rows("Late"),
            ["Route planner | Next: Ask | 5 days late", "Rest better | No live work serves it | 3 days late"],
        );
        client.until(&format!("{GOALS} === 'Rest better, Sail far'"));
    });
    step(client, "in another window it is marked", |_| {
        other.gone("4 days late");
        other.shows("Due 23 December");
        other.has(blocks(JUST_CHANGED), ["Sail far No live work serves it Due 23 December"]);
    });
    step(client, "what another program wrote is marked, and one's own is not", |client| {
        s.write("goals/rest.md", &goal("Rest better", "2026-12-07"));
        client.shows("2 days late");
        client.has(blocks(JUST_CHANGED).called("what another program wrote is marked"), [rest]);
        never_says(client, "2 days late", &["goals/sail.md"]);
        unmarked(client, "Sail far");
    });
    step(client, "a mark stays past one's own change", |client| {
        moves(client, "Route planner", "In a week");
        client.shows("Moved to 16 December");
        unmarked(client, "Route planner");
        client.has(blocks(JUST_CHANGED).called("a mark stays past one's own change"), [rest]);
    });
    step(client, "a page's status set here is marked in the other window alone", |client| {
        client.follow("Route planner");
        client.shows("Due 16 December");
        other.goto(&format!("{}/{ROUTE}", web.origin()));
        other.shows("Due 16 December");
        client.choose("button", "Active");
        client.choose("menuitemradio", "Blocked");
        client.shows("“Route planner” is now blocked");
        other.shows(BEFORE);
        other.has(blocks(CHANGED), ["Blocked"]);
        assert_eq!(other.complaints(), Vec::<String>::new());
    });
    step(client, "and beside it what another program wrote on the page alone is highlighted", |client| {
        s.write(ROUTE, &s.read(ROUTE).replace("next: Ask", "next: Ask again"));
        client.shows("Ask again");
        client.has(highlighted(), ["Ask again"]);
        client.back();
        client.shows(TODAY);
        unmarked(client, "Route planner");
        client.until(&format!("{GOALS} === 'Rest better, Sail far'"));
        never_reloaded(client);
    });
    step(client, "a change shows in its own window before any news of the store comes", |client| {
        s.write("goals/sail.md", &goal("Sail far", "2026-12-05"));
        s.write("goals/rest.md", &goal("Rest better", "2026-12-06"));
        s.write(ROUTE, &project("Route planner", &[]));
        s.commit_all_past_the_gate("store: 3 files");
        client.hold_answers("/api/changes?since=*");
        client.goto(web.origin());
        client.until(&format!("{GOALS} === 'Sail far, Rest better'"));
        moves(client, "Sail far", "In two weeks");
        client.shows("Moved to 23 December");
        client.until(&format!("{GOALS} === 'Rest better, Sail far'"));
        client.has(rows("Late"), ["Rest better | No live work serves it | 3 days late"]);
    });
    step(client, "and so does a page's status", |client| {
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.choose("button", "Active");
        client.choose("menuitemradio", "Blocked");
        client.shows("“Route planner” is now blocked");
        client.until(
            "[...document.querySelectorAll('main header button')].some((at) => at.textContent.trim() === 'Blocked')",
        );
        client.let_answers_come();
    });
    step(client, "a row another program writes while the app saves another is marked", |client| {
        s.write("goals/sail.md", &goal("Sail far", "2026-12-05"));
        s.commit_all_past_the_gate("store: 1 file");
        client.goto(web.origin());
        client.shows("3 days late");
        s.others_write_during_the_next_commit("sed -i s/2026-12-06/2026-12-07/ goals/rest.md");
        moves(client, "Sail far", "In two weeks");
        client.shows("Moved to 23 December");
        client.shows("2 days late");
        client.shows(JUST_CHANGED);
        client.waits_for(blocks(JUST_CHANGED), &format!("with {rest:?}"), |marked| marked.contains(&rest.to_owned()));
    });
}

#[test]
fn ac261h_a_page_that_asked_during_an_unlock_shows_the_tasks_once_it_ends_with_nothing_done_to_it() {
    let s = Sandbox::new().at(NOW);
    s.opted_in_store();
    s.install_hooks();
    s.pinax(&["task", "add", "Ring the notary", "--due", "2026-12-05"]).ok();
    let key = s.export_key_at(&s.store(), "store");
    let listed = s.git(&["ls-files", "-z"]).ok().stdout;
    let (tasks, others): (Vec<_>, Vec<_>) = listed.split_terminator('\0').partition(|path| path.starts_with("tasks/"));
    let mut files: Vec<(&str, String)> = others.into_iter().map(|path| (path, s.read(path))).collect();
    let tasks: Vec<(&str, String)> = tasks.into_iter().map(|path| (path, s.read(path))).collect();
    files.retain(|(path, _)| path.ends_with(".md") || *path == ".pinax-version");
    s.pinax(&["encrypt", "--lock"]).ok();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let mut lock = None;
    let writes = |files: &[(&str, String)]| files.iter().for_each(|(path, text)| s.write(path, text));

    step(client, "a page asks while the tasks are the one thing not decrypted yet", |client| {
        client.open(web.address());
        client.shows(BRAIN_LOCKED);
        let installed = s.installed_key(&s.store());
        std::fs::create_dir_all(installed.parent().expect("a parent")).expect("the key's folder");
        std::fs::copy(&key, &installed).expect("the key installed");
        lock = Some(s.hold_unlock_lock(&s.store()));
        s.filter_at(&s.store());
        writes(&files);
        client.reload();
        client.waits_for(page_text(), "no task yet", |text| !text.contains("Ring the notary"));
        client.does("globalThis.neverReloaded = true");
    });
    step(client, "and shows the task once the unlock ends", |client| {
        writes(&tasks);
        drop(lock.take());
        client.shows("Ring the notary");
        never_reloaded(client);
    });
}

#[test]
fn ac156h_a_store_s_first_task_one_after_a_lock_and_one_changed_elsewhere_show_on_the_open_pages() {
    let s = Sandbox::new().at(NOW);
    s.opted_in_store();
    s.install_hooks();
    s.write("resources/pat-doe.md", &page("Pat Doe", "resource", "active", "2026-12-01", &[("tags", "[person]")]));
    s.write("pinax.toml", "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n");
    s.commit_all_past_the_gate("store: 2 files");
    let key = s.export_key_at(&s.store(), "store");
    let web = s.serve(&[]);
    let day = &mut s.client();
    let (other, person) = (&mut s.client(), &mut s.client());

    step(day, "a store's first task shows on the open day", |day| {
        day.open(web.address());
        day.shows(TODAY);
        day.does("globalThis.neverReloaded = true");
        s.pinax(&["task", "add", "Ring the notary", "--due", "2026-12-05"]).ok();
        day.shows("Ring the notary");
    });
    step(day, "a lock takes it away, and an unlock brings it back, and the next one", |day| {
        s.pinax(&["encrypt", "--lock"]).ok();
        day.gone("Ring the notary");
        s.pinax(&["encrypt", "--unlock", "--key-file", key.to_str().expect("UTF-8")]).ok();
        day.shows("Ring the notary");
        s.pinax(&["task", "add", "Send the rota", "--due", "2026-12-04"]).ok();
        day.shows("Send the rota");
    });
    step(day, "a task added by a command shows in two windows and on its person's page", |day| {
        other.open_let_in_as(day, web.origin());
        other.shows("Ring the notary");
        person.open_let_in_as(day, web.origin());
        person.goto(&format!("{}/resources/pat-doe.md", web.origin()));
        person.shows("Pat Doe");
        for client in [&mut *other, &mut *person] {
            client.does("globalThis.neverReloaded = true");
        }
        let owed = ["task", "add", "Lend the drill", "--owed", "--with", "pat-doe", "--due", "2026-12-04"];
        s.pinax(&owed).ok();
        for client in [&mut *day, &mut *other, &mut *person] {
            client.shows("Lend the drill");
        }
    });
    step(day, "a task changed by a command, then finished in one window, is so in the other", |day| {
        let first = s.keeps_task_due("Ring the harbour", &[], "2026-12-01", Some("2026-12-05"));
        day.shows("Ring the harbour");
        other.shows("Ring the harbour");
        s.pinax(&["task", "set", &first, "--text", "Ring the bank"]).ok();
        for client in [&mut *day, &mut *other] {
            client.shows("Ring the bank");
            client.gone("Ring the harbour");
        }
        day.choose("button", "Done: Ring the bank");
        other.gone("Ring the bank");
        for client in [&mut *day, &mut *other, &mut *person] {
            never_reloaded(client);
        }
        for client in [&mut *other, &mut *person] {
            assert_eq!(client.complaints(), Vec::<String>::new());
        }
    });
}

const LIES_AT: &str = "((within) => {
    const all = [...document.querySelectorAll(`${within} *`)].filter((at) => at.checkVisibility());
    const boxed = (at) => {
        const { left, top, width, height } = at.getBoundingClientRect();
        return [left, top, width, height].map(Math.round);
    };
    const icon = all.find((at) => boxed(at).slice(2).every((side) => side === 48));
    const title = [...icon.parentElement.children].find((at) => at !== icon);
    const sheet = all.find((at) => boxed(at)[2] > 300 && getComputedStyle(at).borderWidth === '1px');
    const [left, top, width] = boxed(sheet);
    const [begins, over, , tall] = boxed(title);
    return { icon: boxed(icon), title: [begins, over + tall / 2].map(Math.round), sheet: [left, top, width] };
})";

#[test]
fn ac180f_the_shape_of_a_page_has_its_icon_title_and_sheet_where_the_page_has_them_in_wide_and_in_narrow() {
    let s = Sandbox::new().at(NOW);
    of_two_pages(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
    });
    for (name, link, shows, width, from) in [
        ("a page awaited in wide", "Route planner", "Opening words.", 1440, 296),
        ("a page awaited in narrow", "The quay", OFF, 760, 16),
    ] {
        step(client, name, |client| {
            client.follow("Projects 2");
            client.shows("Active");
            hold_the_next_answer(client, "GET");
            client.follow(link);
            client.does("asked");
            client.resize(width, 900);
            client.until(&format!("{SHAPE}.length > 0"));
            let awaited = format!("{LIES_AT}('[aria-busy=\"true\"]')");
            let begins = format!("{link}: {from} pixels from the edge");
            let shape = client.waits_for(&awaited, &begins, |shape| shape["icon"][0] == from);
            client.does("release()");
            client.shows(shows);
            client.until(&format!("{SHAPE}.length === 0"));
            let itself = script(&format!("{LIES_AT}('main')"));
            client.has(itself.called(format!("{link} at {width} pixels: its shape, then itself")), shape);
        });
    }
}

#[test]
fn ac263c_ac263d_ac263e_a_locked_store_opens_with_its_password_on_the_page_asked_for_and_other_windows_follow() {
    let s = locked_with_a_password();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();
    let other = &mut s.client();

    step(client, "a page of a locked store asks for the password, and tells nothing of the page", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.offers("heading", BRAIN_LOCKED);
        at(client, &web, PAGE, BRAIN_LOCKED);
        client.shows("Its password opens it, and it stays open until you lock it again.");
        client.gone("Use the key file");
        client.gone("Use your GPG key");
        client.gone("pinax encrypt --unlock");
        client.has("document.querySelectorAll('header, nav').length", 0);
        reads_well(client, BRAIN_LOCKED, shape);
    });
    other.open_let_in_as(client, web.origin());
    step(other, "another window has the locked store too", |other| {
        other.offers("heading", BRAIN_LOCKED);
        other.does("globalThis.neverReloaded = true");
    });
    step(client, "none and a wrong one open nothing", |client| {
        let before = s.tree();
        client.choose("button", OPEN_IT);
        client.shows("Type the password of your brain.");
        client.fill("Password", WRONG);
        client.press_on(&field("Password"), "Enter");
        client.shows(NOT_ITS_PASSWORD);
        client.has_value(&field("Password"), WRONG);
        assert_eq!(s.tree(), before);
        assert!(!s.installed_key(&s.store()).exists(), "no key is installed");
    });
    step(client, "the right one shows the page that was asked for", |client| {
        client.fill("Password", PASSWORD);
        client.gone(NOT_ITS_PASSWORD);
        client.press_on(&field("Password"), "Enter");
        client.offers("heading", SECRET);
        client.gone(IS_OPEN);
        never_reloaded(client);
    });
    step(other, "and the other window its own, by itself", |other| {
        other.offers("heading", TODAY);
        other.shows(SECRET);
        never_reloaded(other);
    });
    step(client, "locked again, both ask for it, and what was typed is gone", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.offers("heading", BRAIN_LOCKED);
        client.has_value(&field("Password"), "");
        other.offers("heading", BRAIN_LOCKED);
    });

    for typed in [PASSWORD, WRONG] {
        is_kept_from_every_answer(client, typed);
    }
    let run = interrupted(client, web);
    for typed in [PASSWORD, WRONG] {
        assert!(!run.stdout.contains(typed) && !run.stderr.contains(typed), "it does not print it");
        s.holds_nowhere(typed);
    }
}

const NOT_BY_THE_KEY: &str = "Your GPG key did not open it.";

#[test]
fn ac263c_ac263d_ac271g_a_store_a_gpg_key_alone_opens_says_when_it_cannot_and_is_tried_again() {
    let s = Sandbox::new().at(NOW);
    let fpr = s.gpg_locked_clone();
    let its_key = s.store().join(RECIPIENTS).join(format!("{fpr}.gpg"));
    let kept = fs::read(&its_key).expect("the key, for the GPG key");
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "no password is asked for", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.offers("heading", BRAIN_LOCKED);
        client.shows("Its GPG key opens it");
        client.offers("button", "Use your GPG key");
        client.shows("main, main@example.invalid. Your computer may ask for its password.");
        client.has_so_many(&field("Password"), 0);
        client.gone(OPEN_IT);
        reads_well(client, "a brain a GPG key opens", shape);
    });
    step(client, "gpg that cannot open it is said to, and nothing is changed", |client| {
        fs::write(&its_key, "no message of gpg's").expect("a file gpg cannot open");
        client.choose("button", "Use your GPG key");
        client.shows("Your brain could not be opened");
        client.shows(NOT_BY_THE_KEY);
        client.shows("Nothing was changed.");
        client.gone(NOT_ITS_PASSWORD);
        reads_well(client, "a GPG key that did not open it", shape);
        assert!(!s.installed_key(&s.store()).exists(), "no key is installed");
    });
    let hooks = s.store().join(".git/hooks");
    step(client, "a hook that cannot be installed is told as that, and not as the key", |client| {
        fs::write(&its_key, &kept).expect("the key as it was");
        fs::remove_dir_all(&hooks).expect("no hooks");
        fs::write(&hooks, "a file where the hooks go").expect("a file");
        client.choose("button", "Use your GPG key");
        client.waits_for(page_text(), "with the hook, and nothing of the key", |text| {
            text.contains("Your brain could not be opened") && text.contains("hooks") && !text.contains(NOT_BY_THE_KEY)
        });
        assert!(!s.installed_key(&s.store()).exists(), "no key is installed");
    });
    step(client, "tried again, it opens", |client| {
        fs::remove_file(&hooks).expect("the file taken away");
        client.choose("button", "Use your GPG key");
        client.offers("heading", TODAY);
        client.gone("Your brain could not be opened");
    });
}

#[test]
fn ac263c_ac263d_a_store_with_other_ways_opens_with_a_gpg_key_that_is_here_or_its_key_file() {
    let (s, key) = locked_with_a_key_file();
    let fpr = s.gpg_key("main");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    s.add_recipient_at(&s.store(), &fpr);
    s.typing(&["encrypt", "--password"], &OWN).ok();
    s.commit_all_past_the_gate("store: 1 file");
    let lock = || s.pinax(&["encrypt", "--lock"]).ok();
    lock();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "the GPG key that is here is named, beside the password and the key file", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.offers("heading", BRAIN_LOCKED);
        client.has_so_many(&field("Password"), 1);
        client.shows("The file you saved when you made this brain. It is often named pinax.key.");
        client.shows("main, main@example.invalid. Your computer may ask for its password.");
        reads_well(client, "a brain with other ways", shape);
    });
    step(client, "it opens the store", |client| {
        client.choose("button", "Use your GPG key instead");
        client.offers("heading", TODAY);
        client.shows(SECRET);
    });
    step(client, "a file that is another key opens nothing", |client| {
        lock();
        client.offers("heading", BRAIN_LOCKED);
        client.picks_a_file("button", "Use the key file instead…", &s.other_key());
        client.shows("This file is not the key of your brain. Nothing was changed.");
        assert!(!s.installed_key(&s.store()).exists(), "no key is installed");
    });
    step(client, "its own does", |client| {
        client.picks_a_file("button", "Use the key file instead…", std::path::Path::new(&key));
        client.offers("heading", TODAY);
        client.shows(SECRET);
    });
}
