use std::collections::BTreeSet;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use pinax_spec::colours::{Paint, Palette, is_near, is_painted, paint, palette, ring};
use pinax_spec::icon::has_the_icon_of_a_tab;
use pinax_spec::reading::{SHAPES, reads_well};
use pinax_spec::site::{
    BASE, FIRST_STORE, FOR_AN_AGENT, ONE_TO_ONE, SITE, Site, WAITING, address, blocks, links, page, pages, planted,
    sandbox, site_check, text_for_an_agent, title, yaml_edited,
};
use pinax_spec::waiting::{Reading, at, focus_where, script, text_of, texts, the_page};
use pinax_spec::walking::step;
use pinax_spec::{Client, checkout, stays_though_it_opens_no_browser};
use serde_json::json;

const PARTS: [&str; 4] = ["Tutorials", "How-to guides", "Reference", "Explanation"];

const FOLDERS: [&str; 4] = ["tutorials/", "guides/", "reference/", "explanation/"];

const PICTURES: &str = "(async (within) => {
    const shown = [...document.querySelectorAll(within)].filter((at) => at.checkVisibility());
    for (const at of shown) {
        at.loading = 'eager';
        await at.decode().catch(() => {});
    }
    return shown.filter((at) => at.naturalWidth > 600).map((at) => `${new URL(at.src).pathname}: ${at.alt}`);
})";

fn pictures(within: &str) -> Reading<Vec<String>> {
    texts(&format!("{PICTURES}({within:?})"))
}

#[test]
fn ac185a_the_front_page_says_what_pinax_is_and_leads_to_what_it_does() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    site.opened(client, BASE, "light", (1440, 900));
    client.offers("heading", "Pinax");
    let said = "document.querySelector('h1').parentElement.innerText.split('\\n').slice(1).join(' ').trim()";
    client.waits_for(text_of(said), "what Pinax is, in two sentences", |said| {
        let sentences = said.split_inclusive(['.', '?', '!']).filter(|sentence| !sentence.trim().is_empty()).count();
        (sentences, said.ends_with('.')) == (2, true)
    });

    let does = script(
        "[...document.querySelectorAll('main li')].filter((at) => at.querySelector('img'))
            .map((at) => [at.innerText.trim(), ...[...at.querySelectorAll('a')].map((link) => link.pathname)])",
    );
    let does = does.map(|does| serde_json::from_value::<Vec<Vec<String>>>(does).expect("what Pinax does"));
    let does = client.waits_for(does, "a list of what Pinax does, each with its words and one link", |does| {
        does.len() >= 4 && does.iter().all(|one| !one[0].is_empty() && one.len() == 2)
    });
    let known: Vec<String> = pages().iter().map(|page| address(page)).collect();
    for one in &does {
        assert!(known.contains(&one[1]) && one[1] != BASE, "each leads to its page: {one:?}");
    }
    let leads: BTreeSet<_> = does.iter().map(|one| &one[1]).collect();
    assert_eq!(leads.len(), does.len(), "each its own page: {does:?}");
    client.waits_for(pictures("main li img"), "a picture for each, its own, that says what it shows", |shown| {
        let is_told = |shown: &String| shown.split_once(": ").is_some_and(|(_, says)| says.len() > 20);
        let apart: BTreeSet<_> = shown.iter().collect();
        (shown.len(), apart.len()) == (does.len(), does.len()) && shown.iter().all(is_told)
    });
    assert_eq!(client.complaints(), Vec::<String>::new());
    let canonical = format!("<link rel=\"canonical\" href=\"{SITE}{BASE}\"");
    assert!(site.file("index.html").contains(&canonical), "it is built for its own address");
}

const TO_THE_OTHER_WAYS: &str = "#with-a-line-in-a-terminal";

const BUTTONS: &str = "[...document.querySelectorAll('.hero .actions a')].map((at) => at.innerText.trim())";

const PART: &str = "(() => {
    const at = document.getElementById('install-it').closest('.sl-heading-wrapper');
    const part = [];
    for (let next = at.nextElementSibling; next && !next.querySelector('h2'); next = next.nextElementSibling) part.push(next);
    return part;
})()";

const MENU: &str = "[...document.querySelectorAll('starlight-toc a')].filter((at) => at.checkVisibility())
    .map((at) => at.innerText.trim())";

#[track_caller]
fn is_come_to(client: &mut Client, page: &str, part: &str) {
    let heading = format!("document.getElementById({:?})?.getBoundingClientRect()", part.trim_start_matches('#'));
    let is_seen = format!("(({{ top, bottom }}) => top >= 0 && bottom <= innerHeight)({heading} ?? {{}})");
    client.until(&format!("location.pathname === {page:?} && location.hash === {part:?} && {is_seen}"));
}

#[test]
fn ac277a_ac277b_ac277d_the_front_page_installs_with_the_agent_and_leads_to_the_other_ways() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    step(client, "the first button leads to the part that installs", |client| {
        site.opened(client, BASE, "light", (1440, 900));
        client.has(texts(BUTTONS).called("the buttons"), ["Install it with your agent", "Make your first store"]);
        client.follow("Install it with your agent");
        is_come_to(client, BASE, "#install-it");
    });
    step(client, "it has the sentence for the agent, to copy, and nothing else to copy", |client| {
        let copied =
            format!("{PART}.flatMap((at) => [...at.querySelectorAll('.copy button')]).map((at) => at.dataset.code)");
        client.has(texts(&copied).called("what is copied"), blocks(&page("index.mdx")));
        client.has(script("document.querySelectorAll('main pre').length").called("the blocks of the page"), json!(1));
        client.has(script("document.querySelectorAll('main code').length").called("all that is code"), json!(1));
    });
    step(client, "one line under it leads to the other ways", |client| {
        let under = format!("{PART}.filter((at) => at.querySelector('a')).map((at) => at.innerText.trim())");
        client.waits_for(texts(&under), "one line, that names both", |lines| {
            lines.len() == 1 && ["terminal", "Nix"].iter().all(|way| lines[0].contains(way))
        });
        let link = format!("{PART}.at(-1).querySelector('a').innerText.trim()");
        let link = client.waits_for(text_of(&link), "its link", |link| !link.is_empty());
        client.follow(&link);
        is_come_to(client, &address(FIRST_STORE), TO_THE_OTHER_WAYS);
    });
    step(client, "the menu of the tutorial lists each way", |client| {
        client.waits_for(texts(MENU), "the four ways, in their order, under Install Pinax", |menu| {
            let ways = menu.iter().skip_while(|one| *one != "Install Pinax").skip(1).take(4).collect::<Vec<_>>();
            let [agent, line, nix, mac] = ways[..] else { return false };
            (agent, line, nix) == (&"With your agent".into(), &"With a line in a terminal".into(), &"With Nix".into())
                && mac.contains("Mac")
        });
    });
    step(client, "the second button leads to the tutorial", |client| {
        site.opened(client, BASE, "light", (1440, 900));
        client.follow("Make your first store");
        client.until(&format!("location.pathname === {:?} && document.querySelector('h1')", address(FIRST_STORE)));
    });
}

#[test]
fn ac185c_each_command_a_page_shows_does_and_prints_what_the_page_says() {
    stays_though_it_opens_no_browser("it alone takes more than ten seconds of CPU, which the gate would wait for");
    for name in pages() {
        sandbox().follows(&name, &page(&name));
    }
    let first = page(FIRST_STORE);
    let shown = "goals/half-marathon.md\n";
    assert!(first.contains(shown), "the page shows what a command prints");
    let fails = |page: String| {
        let s = sandbox();
        catch_unwind(AssertUnwindSafe(|| s.follows("a page that says something untrue", &page))).is_err()
    };
    assert!(fails(first.replacen(shown, "goals/marathon.md\n", 1)), "it prints something else");
    assert!(fails(first.replacen("```console\n", "```console\n$ no-such-program\n", 1)), "no such program");
    assert!(fails(first.replacen("$ pinax init", "$ pinax innit", 1)), "no such command");
}

#[track_caller]
fn refused(says: &[&str], edit: impl FnOnce(&Path)) {
    let s = sandbox();
    let (code, said) = site_check("site", &[], &planted(&s, edit));
    assert_eq!(code, Some(1), "{said}");
    for says in says {
        assert!(said.contains(says), "expected {says:?} in:\n{said}");
    }
}

#[test]
fn ac185f_a_command_or_a_screen_no_page_names_is_on_the_list_and_one_with_a_page_is_not() {
    stays_though_it_opens_no_browser("it alone takes more than ten seconds of CPU, which the gate would wait for");
    let (code, said) = site_check("site", &[], &checkout());
    assert_eq!(code, Some(0), "{said}");
    let on_the_list = |faults: &[(&str, &str)]| {
        let says: Vec<_> = faults.iter().map(|(says, _)| *says).collect();
        let edits: Vec<_> = faults.iter().map(|(_, edit)| *edit).collect();
        refused(&says, |root| yaml_edited(root, WAITING, &edits.join("; ")));
    };
    let has_a_page = format!("the command pinax meet has a page, {ONE_TO_ONE}");
    on_the_list(&[
        ("the command pinax hook is named by no page", "delete held.commands['pinax hook']"),
        ("the command pinax rotate-log is named by no page", "delete held.commands['pinax rotate-log']"),
        ("the screen shut is named by no page", "delete held.screens.shut"),
        (&has_a_page, "held.commands['pinax meet'] = 'ST191'"),
        ("the screen page has a page, ", "held.screens.page = 'ST191'"),
        ("no command pinax juggle", "held.commands['pinax juggle'] = 'ST191'"),
        ("no screen juggling", "held.screens.juggling = 'ST191'"),
        ("the screen terminal has a page, index.mdx", "held.screens.terminal = 'ST191'"),
    ]);
    on_the_list(&[
        ("the command pinax hook has no story and no reason", "held.commands['pinax hook'] = ''"),
        ("the screen shut has no story and no reason", "held.screens.shut = null"),
    ]);
}

#[test]
fn ac185g_a_link_to_nothing_and_a_page_in_none_of_the_four_parts_are_refused() {
    let gone = [
        "/pinax/guides/juggle/",
        "/pinax/tutorials/your-first-store/#no-such-part",
        "/pinax/gone/",
        "../nowhere/",
        "#gone",
    ];
    let gone_from_the_front = "/pinax/guides/gone-from-the-front/";
    refused(&[&gone[..], &[ONE_TO_ONE, gone_from_the_front]].concat(), |root| {
        let docs = root.join("site/src/content/docs");
        let guide = fs::read_to_string(docs.join(ONE_TO_ONE)).expect("the guide");
        let links = format!(
            "[one]({}) [another]({}) <a href=\"{}\">a third</a> [near]({}) [here]({})",
            gone[0], gone[1], gone[2], gone[3], gone[4]
        );
        fs::write(docs.join(ONE_TO_ONE), format!("{guide}\n{links}\n")).expect("links to nothing");
        let front = fs::read_to_string(docs.join("index.mdx")).expect("the front page");
        let button = format!("link: {}", address(FIRST_STORE));
        assert!(front.contains(&button), "{front}");
        let front = front.replacen(&button, &format!("link: {gone_from_the_front}"), 1);
        fs::write(docs.join("index.mdx"), front).expect("a button to nothing");
    });
    refused(&["stray.md", "notes/more.md"], |root| {
        let docs = root.join("site/src/content/docs");
        fs::create_dir_all(docs.join("notes")).expect("a fifth part");
        for page in ["stray.md", "notes/more.md"] {
            fs::write(docs.join(page), "---\ntitle: Stray\ndescription: Nowhere.\n---\n\nText.\n").expect("a page");
        }
    });
    for page in pages() {
        assert!(page == "index.mdx" || FOLDERS.iter().any(|part| page.starts_with(part)), "{page} is in a part");
    }
    let s = sandbox();
    let client = &mut s.client();
    Site::built().opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    let parts = "[...document.querySelectorAll('nav[aria-label=Main] summary')].map((at) => at.innerText.trim())";
    client.has(script(parts).called("the four parts, in their order"), json!(PARTS));
}

type Named = fn(&Palette) -> Paint;

const PAINTED: [(&str, &str, Named); 8] = [
    ("body", "backgroundColor", |of| of.paper),
    ("h1", "color", |of| of.ink),
    ("main .sl-markdown-content p a", "color", |of| of.link),
    (".hero a.primary", "backgroundColor", |of| of.strong),
    (".sidebar-pane", "backgroundColor", |of| of.beside),
    (".sidebar-content a[aria-current=page]", "boxShadow", |of| of.strong),
    ("main .expressive-code pre", "backgroundColor", |of| of.beside),
    ("header.header", "borderBottomColor", |of| of.line),
];

#[track_caller]
fn reads_well_in(shape: (&str, u32)) {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    let mut seen = BTreeSet::new();
    for page in pages() {
        site.opened(client, &address(&page), shape.0, (shape.1, 900));
        client.offers("heading", title(&page).as_str());
        reads_well(client, &page, shape);
        for (part, paints, named) in PAINTED {
            let wanted = named(palette(shape.0));
            let painted = paint(&format!("document.querySelector({part:?})"), None, paints);
            let painted = client.waits_for(
                painted.called(format!("{page} in {}: {part}", shape.0)),
                &format!("{wanted:?}, give or take 2, or not there"),
                |painted| painted.is_none_or(|painted| is_near(painted, wanted)),
            );
            if painted.is_some() {
                seen.insert(part);
            }
        }
        assert_eq!(client.complaints(), Vec::<String>::new(), "{page} in {}", shape.0);
    }
    for (part, what) in [("header a.site-title", "a link"), ("header button[data-open-modal]", "a button")] {
        client.focuses(&at(part));
        is_painted(client, &format!("the ring of {what} in {}", shape.0), ring(), palette(shape.0).strong);
    }
    assert_eq!(seen.len(), PAINTED.len(), "each is somewhere on the site: {seen:?}");
}

#[test]
fn ac185h_ac223a_ac223b_the_site_is_in_wood_and_wax_and_reads_well_in_the_first_shape() {
    reads_well_in(SHAPES[0]);
}

#[test]
fn ac185h_ac223a_ac223b_the_site_is_in_wood_and_wax_and_reads_well_in_the_second_shape() {
    reads_well_in(SHAPES[1]);
}

#[test]
fn ac185h_nothing_scrolls_sideways_on_a_phone() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for page in pages() {
        site.opened(client, &address(&page), "light", (390, 844));
        client.stands_still();
        client.has(script(SIDEWAYS).called(format!("{page}: what scrolls sideways, or is cut, on a phone")), json!([]));
    }
}

const SIDEWAYS: &str = "[document.documentElement, ...document.querySelectorAll('body *')]
    .filter((at) => at.checkVisibility() && at.clientWidth > 1 && at.scrollWidth > at.clientWidth + 1)
    .filter((at) => at === document.documentElement || getComputedStyle(at).overflowX !== 'visible')
    .map((at) => `${at.outerHTML.slice(0, 120)}: ${at.scrollWidth} in ${at.clientWidth}`)";

const REACHED: &str = "(() => {
    const all = [...document.querySelectorAll('a[href], button, select, summary, input, [onclick], [role=\"button\"]')]
        .filter((at) => at.checkVisibility({ visibilityProperty: true }) && !at.disabled && !at.closest('[inert]'));
    globalThis.reached ??= new Set();
    const at = document.activeElement;
    if (at !== document.body) globalThis.reached.add(at);
    return all.filter((one) => !globalThis.reached.has(one)).map((one) => one.outerHTML.slice(0, 120));
})()";

#[track_caller]
fn walked_with_tab(client: &mut Client, page: &str) {
    let reached = texts(REACHED).called(format!("{page}: what is reached"));
    let there = client.waits_for(reached, "more than five", |there| there.len() > 5);
    for _ in 0..there.len() + 5 {
        #[expect(clippy::disallowed_methods, reason = "a walk of the keyboard: Tab goes from wherever the focus is")]
        client.press("Tab");
        client.does(REACHED);
    }
    client.has(script(REACHED).called(format!("{page}: what Tab never comes to")), json!([]));
}

#[test]
fn ac185h_everything_on_a_page_is_reached_with_the_keyboard() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for page in pages() {
        site.opened(client, &address(&page), "light", (1440, 900));
        client.stands_still();
        walked_with_tab(client, &page);
    }
    site.opened(client, &address(ONE_TO_ONE), "dark", (390, 844));
    client.stands_still();
    let menu = "document.activeElement.matches('button') && document.activeElement.innerText.trim() === 'Menu'";
    #[expect(
        clippy::disallowed_methods,
        reason = "a walk of the keyboard: Tab goes from wherever the focus is, and has moved it once it is answered"
    )]
    for _ in 0..10 {
        if client.eval(menu) == json!(true) {
            break;
        }
        client.press("Tab");
    }
    client.press_on(&focus_where(menu), "Enter");
    client.until(
        "document.querySelector('.sidebar-pane a[aria-current=page]').checkVisibility({ visibilityProperty: true })",
    );
    walked_with_tab(client, "the menu on a phone");
    site.opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    client.stands_still();
    client.until("document.querySelector('site-search input')");
    client.press_on(&the_page(), "Control+k");
    client.type_on(&at("dialog[open] input"), "half marathon");
    client.until(&format!("document.querySelector('dialog[open] a[href*={:?}]')", address(FIRST_STORE)));
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac222e_the_text_the_tutorial_gives_an_agent_is_served_whole_as_plain_markdown() {
    let s = sandbox();
    let client = &mut s.client();
    Site::built().opened(client, &address(FIRST_STORE), "light", (1440, 900));
    let named = "document.querySelector('main pre').innerText.match(/https:\\S+\\.md/)?.[0]";
    client.has(
        script(named).called("the address in the first thing to copy"),
        json!(format!("{SITE}{BASE}{FOR_AN_AGENT}")),
    );
    let served = "fetch('/pinax/install-with-an-agent.md').then(async (got) => [got.status, await got.text()])";
    let text = text_for_an_agent();
    client.has(script(served).called("the text"), json!([200, text]));
    assert!(text.starts_with("# "), "it begins with its title, and nothing a site's page has before it");
    assert!(!text.contains("\nimport "), "it is markdown alone");
    let ours = format!("{}{BASE}", SITE.trim_start_matches("https://"));
    let named = |address: &str| text.matches(address).count();
    let itself_and_the_guide_for_the_person = [FOR_AN_AGENT, "guides/keep-the-stores-key/"];
    let allowed: usize = itself_and_the_guide_for_the_person.iter().map(|one| named(&format!("{ours}{one}"))).sum();
    assert_eq!(named(&ours), allowed, "it sends its reader to no other page of the site");
    assert!(links(&text).iter().all(|link| link.starts_with("https://")), "nor to one beside it: {:?}", links(&text));
}

#[test]
fn ac223c_the_tab_of_the_site_has_the_small_form_of_the_icon() {
    let s = sandbox();
    let client = &mut s.client();
    Site::built().opened(client, &address(FIRST_STORE), "light", (1440, 900));
    has_the_icon_of_a_tab(client);
}
