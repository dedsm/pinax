#![allow(clippy::too_many_lines)]

mod computer;
mod films;
mod reports;
mod start;
mod stores;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pinax_spec::{Client, bin, checkout};

type Draw<'d> = &'d mut dyn FnMut(&mut Client);

type State = (&'static str, fn(Draw<'_>));

const SCREENS: [(&str, &[State]); 15] = [
    ("changed", &[("unseen", stores::what_changed), ("none", stores::nothing_changed)]),
    (
        "closed",
        &[
            ("missing", stores::missing),
            ("hidden", stores::hidden_meeting),
            ("locked", stores::locked),
            ("unlocking", stores::unlocking),
            ("unreadable", stores::unreadable),
        ],
    ),
    (
        "computer",
        &[
            ("behind", computer::a_sync_asked_for),
            ("sync", computer::what_a_sync_changes),
            ("refused", computer::a_sync_refused),
            ("synced", computer::synced),
            ("newer", computer::of_a_newer_pinax),
            ("connect", computer::what_is_left_to_connect),
            ("connected", computer::up_to_date_and_connected),
            ("home-manager", computer::by_home_manager),
            ("never", computer::never_looked),
            ("newest", computer::the_newest),
            ("out", computer::a_newer_one_is_out),
            ("update", computer::an_update_is_offered),
            ("busy", computer::an_update_on_its_way),
            ("failed", computer::an_update_that_failed),
            ("after", computer::after_an_update),
            ("part", computer::after_an_update_that_left_a_part),
            ("reports", reports::asked_after_a_sync),
        ],
    ),
    (
        "day",
        &[
            ("newer", computer::a_newer_one_is_told_on_the_day),
            ("update", computer::an_update_is_offered_on_the_day),
            ("reports", reports::told_on_the_day),
            ("busy", stores::busy_day),
            ("quiet", stores::quiet_day),
            ("changed", stores::changed_day),
            ("stopped", stores::stopped_day),
            ("menu", stores::day_menu),
            ("quiet-menu", stores::day_menu_of_quiet_work),
            ("step", stores::step_dialog),
            ("step-done", stores::day_after_a_step),
            ("moved", stores::moved_day),
            ("settled", stores::settled_day),
            ("unsettled", stores::unsettled_day),
            ("refused", stores::refused_day),
            ("hidden", stores::hidden_day),
            ("hidden-menu", stores::hidden_day_menu),
            ("manual-behind", stores::day_of_a_manual_behind),
            ("pinax-behind", stores::day_of_a_pinax_behind),
            ("news", stores::day_of_what_is_new),
        ],
    ),
    ("find", &[("lately", stores::find_lately), ("found", stores::find_found), ("none", stores::find_none)]),
    (
        "inbox",
        &[
            ("notes", stores::inbox_notes),
            ("none", stores::inbox_empty),
            ("picking", stores::inbox_picking),
            ("menu", stores::inbox_menu),
            ("filed", stores::inbox_filed),
            ("capture", stores::capture_dialog),
            ("not-captured", stores::capture_refused),
            ("project", stores::project_dialog),
        ],
    ),
    (
        "list",
        &[
            ("projects", stores::project_list),
            ("goals", stores::goal_list),
            ("areas", stores::area_list),
            ("people", stores::people_list),
            ("meetings", stores::meeting_list),
            ("reviews", stores::review_list),
            ("other", stores::other_list),
        ],
    ),
    (
        "page",
        &[
            ("project", stores::project_page),
            ("changed", stores::changed_page),
            ("since-seen", stores::page_changed_since),
            ("not-compared", stores::page_not_compared),
            ("moving", stores::date_dialog),
            ("status", stores::status_menu),
            ("first-step", stores::first_step_dialog),
            ("finished", stores::finished_page),
            ("blocked", stores::blocked_page),
            ("long", stores::long_page),
            ("plain", stores::plain_page),
            ("goal", stores::goal_page),
            ("goal-tasks", stores::goal_with_tasks),
            ("milestone-reached", stores::milestone_reached),
            ("milestone-adding", stores::milestone_dialog),
            ("milestone-day", stores::milestone_day_dialog),
            ("milestones-none", stores::no_milestones),
            ("area", stores::area_page),
            ("person", stores::person_page),
            ("person-settled", stores::settled_person),
            ("person-two", stores::person_met_twice),
            ("person-unplanned", stores::person_unplanned),
            ("person-changed", stores::changed_person),
            ("series", stores::regular_meeting),
            ("series-no-date", stores::regular_meeting_with_no_next_date),
            ("meeting", stores::meeting_today),
            ("meeting-ahead", stores::meeting_ahead),
            ("meeting-prepared", stores::meeting_prepared),
            ("meeting-held", stores::meeting_held),
            ("meeting-refused", stores::topic_refused),
            ("meeting-deciding", stores::decision_dialog),
            ("meeting-noted", stores::notes_saved),
            ("meeting-notes-changed", stores::notes_changed),
            ("meeting-closing", stores::closing_dialog),
            ("meeting-closing-planned", stores::closing_dialog_of_one_planned),
            ("meeting-closing-no-date", stores::closing_dialog_with_no_date),
            ("meeting-hiding", stores::meeting_with_the_menu_of_the_eye),
            ("meeting-alone", stores::meeting_alone),
            ("meeting-alone-shown", stores::meeting_alone_with_all_it_holds),
            ("person-evidence", stores::person_evidence),
            ("person-review-missing", stores::person_review_missing),
            ("review", stores::review_open),
            ("review-begun", stores::review_begun),
            ("review-changed", stores::review_changed),
            ("review-finished", stores::review_finished),
            ("review-yours", stores::review_yours),
            ("evidence", stores::evidence_saved),
        ],
    ),
    (
        "reports",
        &[
            ("list", reports::listed),
            ("off", reports::none_and_off),
            ("done", reports::one_put_away),
            ("unread", reports::one_not_read),
            ("long", reports::a_long_one),
        ],
    ),
    ("shut", &[("used", stores::used_address), ("no-key", stores::no_key)]),
    (
        "start",
        &[
            ("first", start::first),
            ("open-address", start::open_address),
            ("open-bringing", start::open_bringing),
            ("not-fetched", start::not_fetched),
            ("open-password", start::open_password),
            ("password-wrong", start::password_wrong),
            ("open-key-file", start::open_by_a_key_file),
            ("open-done", start::open_done),
            ("locked-here", start::locked_here),
            ("open-other-ways", start::open_other_ways),
            ("programs", start::both_missing),
            ("program", start::one_missing),
            ("gpg", start::gpg),
            ("gpg-several", start::several_gpg_keys),
            ("gpg-password", start::beside_gpg),
            ("words", start::six),
            ("own", start::own),
            ("differ", start::differ),
            ("weak", start::weak),
            ("advanced", start::advanced),
            ("key-file", start::by_a_key_file),
            ("folder-there", start::folder_there),
            ("save", start::save),
            ("still-here", start::still_here),
            ("good", start::good),
            ("not-written", start::not_written),
            ("not-whole", start::not_whole),
            ("ready", start::ready),
            ("ready-both", start::ready_for_both),
            ("ready-one", start::ready_for_one),
            ("ready-nothing-to-offer", start::ready_with_nothing_to_offer),
            ("ready-named", start::ready_named),
            ("ready-no-copy", start::ready_with_no_copy),
            ("not-started", start::not_started),
            ("none-connected", start::none_connected),
        ],
    ),
    (
        "task",
        &[
            ("owed", stores::task_owed),
            ("of-nobody", stores::task_of_nobody),
            ("for-a-page", stores::task_for_a_page),
            ("finished", stores::task_finished),
            ("moving", stores::task_dated),
            ("putting", stores::task_under),
        ],
    ),
    (
        "tasks",
        &[
            ("open", stores::tasks_open),
            ("finished", stores::tasks_finished),
            ("none", stores::tasks_none),
            ("new", stores::new_task_dialog),
            ("not-added", stores::new_task_refused),
            ("added", stores::task_added),
        ],
    ),
    (
        "terminal",
        &[
            ("session", stores::session_open),
            ("none", stores::session),
            ("waiting", stores::session_waiting),
            ("large", stores::session_large),
            ("menu", stores::session_menu),
            ("day", stores::session_of_the_day),
            ("task", stores::session_on_a_task),
            ("to-move", stores::session_to_move),
            ("not-told", stores::session_not_told),
            ("to-end", stores::session_to_end),
            ("ended", stores::session_ended),
            ("outside", stores::session_outside),
            ("others", stores::session_others),
            ("not-started", stores::session_not_started),
            ("page-shown", stores::session_page_shown),
            ("off", stores::sessions_off),
        ],
    ),
    ("waiting", &[("day", stores::waiting_day), ("list", stores::waiting_list), ("page", stores::waiting_page)]),
];

const SHAPES: [(&str, u32, u32); 2] = [("wide", 1440, 900), ("narrow", 760, 900)];

const SCHEMES: [&str; 2] = ["light", "dark"];

const USAGE: &str = "usage: scripts/dev draw [--screens <folder>] (--list | <folder>) [<screen>[-<state>]…]";

const FAILED: u8 = 1;

const MISUSED: u8 = 2;

struct Asked {
    screens: PathBuf,
    folder: Option<PathBuf>,
    named: Vec<String>,
}

fn asked() -> Option<Asked> {
    let (mut screens, mut listing, mut rest) = (checkout().join("web/src"), false, Vec::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--screens" => screens = args.next()?.into(),
            "--list" => listing = true,
            flag if flag.starts_with('-') => return None,
            _ => rest.push(arg),
        }
    }
    let folder =
        if listing { None } else { Some(std::path::absolute((!rest.is_empty()).then(|| rest.remove(0))?).ok()?) };
    Some(Asked { screens, folder, named: rest })
}

fn exports_a_screen(source: &str) -> bool {
    let names = |line: &str| line.split(|c: char| !c.is_alphanumeric()).any(|word| word.ends_with("Screen"));
    source.lines().any(|line| line.starts_with("export ") && names(line))
}

fn screens_in(folder: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut screens = Vec::new();
    for entry in walkdir::WalkDir::new(folder) {
        let path = entry?.into_path();
        if path.extension().is_some_and(|kind| kind == "tsx") && exports_a_screen(&fs::read_to_string(&path)?) {
            screens.extend(path.file_stem().map(|name| (name.to_string_lossy().into_owned(), path.clone())));
        }
    }
    screens.sort();
    Ok(screens)
}

fn unmatched(app: &[(String, PathBuf)]) -> Vec<String> {
    let declared = |name: &str| SCREENS.iter().any(|(screen, states)| *screen == name && !states.is_empty());
    let undeclared = app.iter().filter(|(screen, _)| !declared(screen));
    let gone = SCREENS.iter().filter(|(screen, _)| !app.iter().any(|(held, _)| held == screen));
    let twice = app.windows(2).filter(|pair| pair[0].0 == pair[1].0);
    undeclared
        .map(|(screen, _)| format!("the screen {screen} declares no state: give it one in tests/pictures/main.rs"))
        .chain(gone.map(|(screen, _)| format!("the app has no screen {screen}, whose states are declared")))
        .chain(twice.map(|pair| {
            let [(screen, one), (_, other)] = [&pair[0], &pair[1]];
            format!("two files hold a screen {screen}, {} and {}: name one otherwise", one.display(), other.display())
        }))
        .collect()
}

fn names(screen: &str, state: &str) -> Vec<(String, &'static str, u32, u32)> {
    let shapes = SHAPES.iter().flat_map(|shape| SCHEMES.map(|scheme| (shape, scheme)));
    shapes
        .map(|((shape, width, height), scheme)| {
            (format!("{screen}-{state}-{scheme}-{shape}.png"), scheme, *width, *height)
        })
        .collect()
}

fn failed(whys: &[String], code: u8) -> ExitCode {
    whys.iter().for_each(|why| eprintln!("draw: {why}"));
    ExitCode::from(code)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some((way @ ("--begin" | "--record"), rest)) = args.split_first().map(|(way, rest)| (way.as_str(), rest)) {
        return match films::films(rest, way == "--record") {
            Ok(()) => ExitCode::SUCCESS,
            Err(films::Wrong::Misused(why)) => failed(&[why], MISUSED),
            Err(films::Wrong::Failed(why)) => failed(&[why], FAILED),
        };
    }
    let Some(asked) = asked() else { return failed(&[USAGE.to_owned()], MISUSED) };
    let app = match screens_in(&asked.screens) {
        Ok(app) => app,
        Err(why) => return failed(&[format!("{} cannot be read ({why})", asked.screens.display())], FAILED),
    };
    let wrong = unmatched(&app);
    if !wrong.is_empty() {
        return failed(&wrong, FAILED);
    }
    let app: Vec<String> = app.into_iter().map(|(screen, _)| screen).collect();
    let every =
        SCREENS.iter().flat_map(|(screen, states)| states.iter().map(move |(state, draw)| (*screen, *state, *draw)));
    let is_asked = |screen: &str, state: &str, name: &str| {
        name == screen || name.strip_prefix(screen).and_then(|rest| rest.strip_prefix('-')) == Some(state)
    };
    let unknown =
        asked.named.iter().filter(|name| !every.clone().any(|(screen, state, _)| is_asked(screen, state, name)));
    let unknown: Vec<String> = unknown.map(|name| format!("no screen {name}: one of {}", app.join(", "))).collect();
    if !unknown.is_empty() {
        return failed(&unknown, MISUSED);
    }
    let wanted = |screen: &str, state: &str| {
        asked.named.is_empty() || asked.named.iter().any(|name| is_asked(screen, state, name))
    };
    let states = every.filter(|(screen, state, _)| wanted(screen, state));
    let states: Vec<_> = states.map(|(screen, state, draw)| (names(screen, state), draw)).collect();
    if let Some(folder) = &asked.folder {
        if !bin().is_file() {
            return failed(&[format!("no pinax to draw from at {}", bin().display())], FAILED);
        }
        if let Err(why) = fs::create_dir_all(folder) {
            return failed(&[format!("{} cannot be made ({why})", folder.display())], FAILED);
        }
        let drawn = std::thread::scope(|scope| {
            let drawing: Vec<_> = states
                .iter()
                .map(|(names, draw)| {
                    scope.spawn(move || {
                        draw(&mut |client| {
                            for (name, scheme, width, height) in names {
                                client.picture(&folder.join(name), scheme, (*width, *height));
                            }
                        });
                    })
                })
                .collect();
            drawing.into_iter().map(|state| state.join().is_ok()).collect::<Vec<_>>()
        });
        let undrawn = states.iter().zip(drawn).filter(|(_, drawn)| !drawn);
        let undrawn: Vec<String> = undrawn.map(|((names, _), _)| format!("{} was not drawn", names[0].0)).collect();
        if !undrawn.is_empty() {
            return failed(&undrawn, FAILED);
        }
    }
    states.iter().flat_map(|(names, _)| names).for_each(|(name, ..)| println!("{name}"));
    ExitCode::SUCCESS
}
