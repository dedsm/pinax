use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use pinax_spec::pictures_drawn::{draw, draw_from, files, states};
use pinax_spec::{Sandbox, checkout, copy_tree};

fn screens(folder: &Path) -> Vec<String> {
    let files = walkdir::WalkDir::new(folder).into_iter().map(|entry| entry.expect("an entry of the app").into_path());
    let drawn = files.filter(|path| {
        let source = || fs::read_to_string(path).expect("a screen's source");
        let is_drawn = |line: &str| line.starts_with("export ") && line.contains("Screen");
        path.extension().is_some_and(|kind| kind == "tsx") && source().lines().any(is_drawn)
    });
    drawn.map(|path| path.file_stem().expect("a name").to_str().expect("UTF-8").to_owned()).collect()
}

#[test]
fn ac127b_the_pictures_are_drawn_from_the_built_binary() {
    let s = Sandbox::new();
    let folder = s.root().join("pictures");
    let drawn = draw_from(&s.root().join("no-such-pinax"), &[folder.to_str().expect("UTF-8"), "day"]);
    assert_eq!((drawn.code, drawn.list), (Some(1), Vec::new()), "{}", drawn.said);
    assert!(drawn.said.contains("no-such-pinax"), "{}", drawn.said);
    assert_eq!(files(&folder), BTreeSet::new());
}

#[test]
fn ac189c_the_list_is_the_same_each_time_and_holds_every_screen_of_the_app() {
    let (first, again) = (draw(&["--list"]), draw(&["--list"]));
    assert_eq!(first.code, Some(0), "{}", first.said);
    assert_eq!(first.list, again.list);
    let states = states(&first.list);
    let app = checkout().join("web/src");
    let of_a_feature = screens(&app.join("features"));
    assert!(
        ["day", "page", "task"].iter().all(|screen| of_a_feature.iter().any(|held| held == screen)),
        "{of_a_feature:?}"
    );
    for screen in screens(&app) {
        let prefix = format!("{screen}-");
        assert!(states.iter().any(|state| state.starts_with(&prefix)), "expected a picture of {screen} in {states:?}");
    }
}

#[test]
fn ac189c_a_screen_that_declares_no_state_fails_by_name_and_so_does_one_there_is_not() {
    let s = Sandbox::new();
    let planted = s.root().join("app");
    copy_tree(&checkout().join("web/src"), &planted);
    let feature = planted.join("features/harbour");
    fs::create_dir_all(&feature).expect("the planted feature");
    let harbour = "export const HarbourScreen = () => null\n";
    fs::write(feature.join("harbour.tsx"), harbour).expect("a screen that declares none");
    fs::write(feature.join("piece.tsx"), "export const Piece = () => null\n").expect("a part of a screen");
    let folder = s.root().join("pictures");
    let (planted, out) = (planted.to_str().expect("UTF-8"), folder.to_str().expect("UTF-8"));
    for asked in
        [&["--screens", planted, out][..], &["--screens", planted, "--list"], &["--screens", planted, out, "day"]]
    {
        let drawn = draw(asked);
        assert_eq!(drawn.code, Some(1), "{asked:?}: {}", drawn.said);
        assert!(drawn.said.contains("harbour"), "{asked:?}: {}", drawn.said);
        assert!(!drawn.said.contains("piece") && !drawn.said.contains("day"), "{asked:?}: {}", drawn.said);
        assert_eq!(drawn.list, Vec::<String>::new(), "{asked:?}");
    }
    fs::remove_file(feature.join("harbour.tsx")).expect("the screen that declares none, gone");
    fs::write(feature.join("day.tsx"), "export const DayScreen = () => null\n").expect("a screen named as another is");
    let twice = draw(&["--screens", planted, "--list"]);
    assert_eq!((twice.code, twice.list), (Some(1), Vec::new()), "{}", twice.said);
    assert!(twice.said.contains("features/harbour/day.tsx"), "{}", twice.said);
    let unknown = draw(&[out, "lighthouse"]);
    assert_eq!(unknown.code, Some(2), "{}", unknown.said);
    assert!(unknown.said.contains("lighthouse"), "{}", unknown.said);
    assert_eq!(files(&folder), BTreeSet::new(), "nothing is drawn");
}
