use std::collections::BTreeSet;
use std::fs;

use pinax_spec::noted::news;
use pinax_spec::pictures_drawn::{SHAPES, draw, draw_from, files, states};
use pinax_spec::waiting::script;
use pinax_spec::{Client, Sandbox, bin};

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

const OF_EACH_KIND: [&str; 14] = [
    "changed-unseen",
    "closed-absent",
    "day-busy",
    "day-menu",
    "day-step",
    "find-lately",
    "inbox-capture",
    "inbox-project",
    "list-people",
    "page-first-step",
    "page-meeting-refused",
    "tasks-new",
    "tasks-not-added",
    "terminal-session",
];

#[test]
fn ac247d_what_is_new_is_drawn_as_one_thing_however_many_notes_pinax_holds() {
    let s = Sandbox::new();
    let (pinax, said) = (bin(), s.root().join("said"));
    let asks = format!("'{}' health --no-fetch --class store >> '{}'", pinax.display(), said.display());
    let noting = format!("[ \"$1\" != web ] || {asks}\nexec '{}' \"$@\"", pinax.display());
    let folder = s.root().join("pictures");
    let drawn = draw_from(&s.program("noting", &noting), &[folder.to_str().expect("UTF-8"), "day-news"]);
    assert_eq!(drawn.code, Some(0), "{}", drawn.said);
    let said = fs::read_to_string(said).expect("what is said of the store that is drawn");
    assert!(news().len() > 1, "Pinax holds more than is drawn");
    let new: Vec<_> = said.lines().filter(|line| line.contains("new in Pinax")).collect();
    assert_eq!(new, ["1 new in Pinax — run pinax sync"], "{said}");
}

#[test]
fn ac250c_two_drawings_from_one_tree_and_one_store_give_the_same_pictures() {
    let s = Sandbox::new();
    let drawn = ["one", "other"].map(|name| {
        let folder = s.root().join(name);
        let drawn = draw(&[&[folder.to_str().expect("UTF-8")], &OF_EACH_KIND[..]].concat());
        assert_eq!(drawn.code, Some(0), "{}", drawn.said);
        (folder, drawn.list)
    });
    let [(one, list), (other, again)] = &drawn;
    assert_eq!((list.len(), list), (OF_EACH_KIND.len() * SHAPES.len(), again), "each state in each shape");
    let read = |folder: &std::path::Path, name: &str| fs::read(folder.join(name)).expect("a picture");
    let differ: Vec<_> = list.iter().filter(|name| read(one, name) != read(other, name)).collect();
    assert!(differ.is_empty(), "drawn otherwise the second time: {differ:?}");
}
