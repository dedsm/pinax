use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use pinax_spec::waiting::script;
use pinax_spec::{Client, Sandbox, checkout, copy_tree};

const SHAPES: [(&str, u32); 4] =
    [("light-wide", 1440), ("dark-wide", 1440), ("light-narrow", 760), ("dark-narrow", 760)];

struct Drawn {
    code: Option<i32>,
    list: Vec<String>,
    said: String,
}

#[track_caller]
fn draw(args: &[&str]) -> Drawn {
    draw_from(&pinax_spec::bin(), args)
}

#[track_caller]
fn draw_from(pinax: &Path, args: &[&str]) -> Drawn {
    let program = std::env::var_os("NEXTEST_BIN_EXE_pinax-pictures").map(PathBuf::from);
    let program = program.expect("expected the program `scripts/dev draw` runs, pinax-pictures");
    let out = Command::new(program).env("PINAX_BIN", pinax).args(args).output().expect("it runs");
    Drawn {
        code: out.status.code(),
        list: String::from_utf8(out.stdout).expect("UTF-8").lines().map(str::to_owned).collect(),
        said: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn files(folder: &Path) -> BTreeSet<String> {
    let Ok(held) = fs::read_dir(folder) else { return BTreeSet::new() };
    held.map(|entry| entry.expect("an entry").file_name().into_string().expect("UTF-8")).collect()
}

#[track_caller]
fn size(picture: &[u8]) -> (u32, u32) {
    assert!(picture.starts_with(b"\x89PNG\r\n\x1a\n"), "expected a PNG");
    let at = |from: usize| u32::from_be_bytes(picture[from..from + 4].try_into().expect("four bytes"));
    (at(16), at(20))
}

const GROUND: &str = "(async (bytes) => {
    const drawn = await createImageBitmap(new Blob([Uint8Array.from(bytes)], { type: 'image/png' }));
    const pen = new OffscreenCanvas(drawn.width, drawn.height).getContext('2d');
    pen.drawImage(drawn, 0, 0);
    const [red, green, blue] = pen.getImageData(2, drawn.height - 2, 1, 1).data;
    return red + green + blue;
})";

#[track_caller]
fn has_a_ground(client: &mut Client, what: &str, picture: &[u8], wanted: &str, is_it: fn(u64) -> bool) {
    client.does(&format!("void (globalThis.picture = {picture:?})"));
    let ground = script(&format!("{GROUND}(picture)")).called(format!("{what}: how bright it is"));
    client.waits_for(ground, wanted, |ground| ground.as_u64().is_some_and(is_it));
}

#[track_caller]
fn states(list: &[String]) -> BTreeSet<String> {
    let names = list.iter().map(|name| {
        let shape = SHAPES.iter().find_map(|(shape, _)| name.strip_suffix(&format!("-{shape}.png")));
        shape.unwrap_or_else(|| panic!("expected {name} to say light or dark, wide or narrow")).to_owned()
    });
    names.collect()
}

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
fn ac127b_a_screen_is_drawn_in_each_of_its_states_light_and_dark_and_at_both_widths_and_listed() {
    let s = Sandbox::new();
    let folder = s.root().join("pictures");
    let drawn = draw(&[folder.to_str().expect("UTF-8"), "day"]);
    assert_eq!(drawn.code, Some(0), "{}", drawn.said);
    let states = states(&drawn.list);
    assert!(states.len() > 1 && states.iter().all(|state| state.starts_with("day-")), "{states:?}");
    let all: BTreeSet<String> =
        states.iter().flat_map(|state| SHAPES.map(|(shape, _)| format!("{state}-{shape}.png"))).collect();
    assert_eq!(drawn.list.iter().cloned().collect::<BTreeSet<_>>(), all, "each state in each shape");
    assert_eq!(drawn.list.len(), all.len(), "each listed once: {:?}", drawn.list);
    assert_eq!(files(&folder), all, "what it lists is what it drew");
    let mut client = s.client();
    client.open("about:blank");
    for state in &states {
        for width in ["wide", "narrow"] {
            let is_light: fn(u64) -> bool = |ground| ground > 600;
            for (scheme, wanted, is_it) in
                [("light", "over 600", is_light), ("dark", "under 200", |ground| ground < 200)]
            {
                let what = format!("{state}-{scheme}-{width}.png");
                let picture = fs::read(folder.join(&what)).expect("a picture");
                has_a_ground(&mut client, &what, &picture, wanted, is_it);
            }
        }
    }
    let mut seen = BTreeSet::new();
    for state in &states {
        for (shape, width) in SHAPES {
            let picture = fs::read(folder.join(format!("{state}-{shape}.png"))).expect("a picture");
            assert_eq!(size(&picture).0, width, "{state}-{shape}");
            assert!(seen.insert(picture), "{state}-{shape} is another picture again");
        }
    }
    let listed = draw(&["--list", "day"]);
    assert_eq!((listed.code, listed.list), (Some(0), drawn.list), "{}", listed.said);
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
