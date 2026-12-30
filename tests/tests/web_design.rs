use std::collections::BTreeSet;

use pinax_spec::colours::{DARK, LIGHT, Palette, ground_under, is_painted, nothing_is_cold, paint, ring, that_says};
use pinax_spec::day_shown::{LATE, NOW, TODAY};
use pinax_spec::icon::has_the_icon_of_a_tab;
use pinax_spec::reading::at;
use pinax_spec::waiting::{field, named};
use pinax_spec::walking::step;
use pinax_spec::web_checked::{features, lints, pairs, uses};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Run, stays_though_it_opens_no_browser};

fn crossings(run: &Run) -> BTreeSet<BTreeSet<String>> {
    let mut named: Vec<BTreeSet<String>> = Vec::new();
    for line in format!("{}{}", run.stdout, run.stderr).lines() {
        if line.trim_start().starts_with("error ") {
            named.push(BTreeSet::new());
        }
        if let Some(last) = named.last_mut() {
            last.extend(line.split_whitespace().filter_map(|word| word.strip_prefix("src/")).map(str::to_owned));
        }
    }
    named.into_iter().collect()
}

#[test]
fn ac189b_each_import_that_crosses_the_features_fails_the_check_with_its_files_and_no_other_does() {
    stays_though_it_opens_no_browser("it alone takes more than ten seconds of CPU, which the gate would wait for");
    let s = features();
    let sound = lints(&s);
    assert_eq!(sound.code, 0, "{}{}", sound.stdout, sound.stderr);
    let mut planted: BTreeSet<BTreeSet<String>> = BTreeSet::new();
    let mut plant = |files: &[(&str, String)], named: &[&str]| {
        for (file, text) in files {
            s.write(&format!("web/src/{file}"), text);
        }
        planted.insert(named.iter().map(|file| (*file).to_owned()).collect());
    };
    for (row, used, name) in pairs() {
        if used <= row {
            let file = format!("features/{}/uses-{}.ts", name.0, name.1);
            let text = uses(&format!("../{}", name.1), name.1);
            plant(&[(&file, text)], &[&file, &format!("features/{}/index.ts", name.1)]);
        }
    }
    let of_a_type = "import type { day } from '../day'\n\nexport type Day = typeof day\n";
    plant(&[("features/find/types.ts", of_a_type.to_owned())], &["features/find/types.ts", "features/day/index.ts"]);
    plant(
        &[("features/day/within.ts", uses("../work/own", "work"))],
        &["features/day/within.ts", "features/work/own.ts"],
    );
    plant(&[("app.tsx", uses("./features/work/own", "work"))], &["app.tsx", "features/work/own.ts"]);
    plant(&[("shared/feature.ts", uses("../features/find", "find"))], &["shared/feature.ts", "features/find/index.ts"]);
    plant(&[("start.ts", uses("./features/find", "find"))], &["start.ts", "features/find/index.ts"]);
    plant(
        &[
            ("features/harbour/index.ts", "export const harbour = 'harbour'\n".to_owned()),
            ("features/day/harbour.ts", uses("../harbour", "harbour")),
        ],
        &["features/day/harbour.ts", "features/harbour/index.ts"],
    );
    let round = |to: &str, named: &str, made: &str| {
        format!("import type {{ {named} }} from '{to}'\n\nexport type {made} = {named} | null\n")
    };
    for (one, other, to, back) in [
        ("features/day/one.ts", "features/day/other.ts", "./other", "./one"),
        ("shared/one.ts", "shared/other.ts", "./other", "./one"),
        ("shared/text/one.ts", "shared/round.ts", "../round", "./text/one"),
    ] {
        plant(&[(one, round(to, "Other", "One")), (other, round(back, "One", "Other"))], &[one, other]);
    }
    let run = lints(&s);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert_eq!(crossings(&run), planted, "{}{}", run.stdout, run.stderr);
}

const HERE: &str = "[...document.querySelectorAll('[aria-current=page]')].filter((at) => at.checkVisibility())
    .flatMap((at) => [at, at.closest('li')]).find((at) => getComputedStyle(at, '::after').content !== 'none')";

const TAB: &str = "[...document.querySelectorAll('main nav a[aria-current]')].find((at) => at.checkVisibility() \
    && at.closest('nav').textContent.includes('Milestones'))";

fn icon_beside(words: &str) -> String {
    format!("{}?.querySelector('svg')", that_says("main button", words))
}

#[track_caller]
fn is_in_wood_and_wax(of: &Palette) {
    let s = clean_store(NOW);
    s.write("pinax.toml", "[limits.active]\nmax = 4\n");
    s.write("goals/far.md", &page("Sail far", "goal", "active", "2026-12-01", &[]));
    let sections = "\n## Why\n\nIt follows [[train]].\n\n## Milestones\n\n- [ ] 2026-12-20 — the first boat\n";
    let late = [("due", "2026-12-04"), ("parent", "[[far]]"), ("next", "sign")];
    s.write("projects/pilot.md", &(project("Customs pilot", &late) + sections));
    s.write("projects/train.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write("projects/old.md", &page("Old works", "project", "done", "2026-12-01", &[("finished", "2026-12-08")]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let title = "[...document.querySelectorAll('h1')].find((at) => at.checkVisibility())";

    step(client, "the day: its grounds, its words, where one is and what presses", |client| {
        client.open_as(web.address(), of.scheme, (1440, 900));
        client.shows(TODAY);
        client.shows(LATE);
        is_painted(client, "the page", ground_under(title), of.page);
        is_painted(client, "the sheet", ground_under("document.querySelector('main li')"), of.sheet);
        is_painted(client, "a title", paint(title, None, "color"), of.ink);
        is_painted(client, "a second line", paint(&that_says("main *", "Next: sign"), None, "color"), of.quiet);
        is_painted(client, "the mark of where one is", paint(HERE, Some("::after"), "backgroundColor"), of.strong);
        let bar = "document.querySelector('[role=progressbar]')";
        is_painted(client, "how much is carried", paint(bar, None, "backgroundColor"), of.strong);
        is_painted(client, "what is late", paint(&that_says("main *", "5 days late"), None, "color"), of.red);
        is_painted(client, "what is soon", paint(&that_says("main *", "Due tomorrow"), None, "color"), of.amber);
        for (kind, name) in [("link", "Pinax"), ("button", "Capture")] {
            client.focuses(&named(kind, name));
            is_painted(client, &format!("the ring of {name}"), ring(), of.strong);
        }
        nothing_is_cold(client);
    });
    step(client, "a page: its links, the line under its tab and its status", |client| {
        at(client, &web, "projects/pilot.md", "It follows");
        for link in ["Sail far", "Book the train"] {
            is_painted(client, link, paint(&that_says("main a", link), None, "color"), of.link);
        }
        let in_your_work = "document.querySelector('[role=treeitem][aria-current=true] > div')";
        is_painted(client, "its mark in your work", paint(in_your_work, Some("::after"), "backgroundColor"), of.strong);
        let find =
            "[...document.querySelectorAll('header button')].find((at) => at.textContent.includes('Find a page'))";
        is_painted(client, "the way to find a page", paint(find, None, "backgroundColor"), of.control);
        is_painted(client, "the line under its tab", paint(TAB, Some("::after"), "backgroundColor"), of.strong);
        is_painted(client, "active", paint(&icon_beside("Active"), None, "color"), of.green);
        nothing_is_cold(client);
        at(client, &web, "projects/old.md", "Old works");
        is_painted(client, "done", paint(&icon_beside("Done"), None, "color"), of.purple);
        nothing_is_cold(client);
    });
    step(client, "a box: its ground, the ring of its field and the main button", |client| {
        at(client, &web, "lists/tasks", "Tasks");
        client.choose("button", "New task");
        client.offers("dialog", "A new task");
        client.type_on(&field("What is to be done?"), "Mend the net");
        is_painted(client, "the box", ground_under("document.querySelector('[role=dialog] h1')"), of.dialog);
        is_painted(client, "the ring of the focus", ring(), of.strong);
        let add = that_says("[role=dialog] button", "Add");
        is_painted(client, "the main button", paint(&add, None, "backgroundColor"), of.strong);
        nothing_is_cold(client);
    });
}

#[test]
fn ac223a_the_app_is_in_wood_and_wax_in_light() {
    is_in_wood_and_wax(&LIGHT);
}

#[test]
fn ac223a_the_app_is_in_wood_and_wax_in_dark() {
    is_in_wood_and_wax(&DARK);
}

#[test]
fn ac223c_the_tab_of_the_app_has_the_small_form_of_the_icon() {
    let s = clean_store(NOW);
    let web = s.serve(&[]);
    let client = &mut s.client();
    client.open(web.address());
    client.shows(TODAY);
    has_the_icon_of_a_tab(client);
    assert_eq!(client.complaints(), Vec::<String>::new());
}
