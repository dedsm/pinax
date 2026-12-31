use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use pinax_spec::filmed::{DAY, MAKES_A_STORE, WALKS, store, walk};
use pinax_spec::first_start::CLAUDE;
use pinax_spec::inbox::is_there;
use pinax_spec::site::{
    BASE, FIRST_STORE, ONE_TO_ONE, Site, address, films, page, pages, planted, published, published_with, sandbox,
    steps_of, videos_of,
};
use pinax_spec::typed::LOCKED_KEY;
use pinax_spec::waiting::{script, texts};
use pinax_spec::{Client, checkout, stays_though_it_opens_no_browser};
use serde_json::{Value, json};

#[test]
fn ac188a_the_front_page_has_the_tour_where_the_day_was_and_its_steps_closed_under_it() {
    let s = sandbox();
    let client = &mut s.client();
    let site = Site::built();
    site.opened(client, BASE, "light", (1440, 900));
    let shown = films(client);
    let is_recorded = WALKS.iter().any(|walk| site.has(&format!("videos/{}.webm", walk.name)));
    assert!(site.has("videos/tour.png") && !is_recorded, "a build that is not published records none");
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(
        (shown[0].src.as_str(), shown[0].poster.as_str()),
        ("/pinax/videos/tour.webm", "/pinax/videos/tour.png")
    );
    let first = "document.querySelector('main :is(img, video)').matches('video')";
    client.has(script(first).called("it comes before every picture"), true);
    let under = "document.querySelector('main video + details')";
    let summary = format!("{under}?.querySelector('summary').innerText.trim()");
    client.has(script(&summary).called("under it"), "What the tour shows");
    let steps = format!(
        "[...{under}.querySelectorAll('ol > li')].filter((at) => at.checkVisibility()).map((at) => at.innerText)"
    );
    client.has(script(&steps).called("closed at first"), json!([]));
    client.click("What the tour shows");
    client.until(&format!("{under}.open"));
    let steps = client.waits_for(texts(&steps), "a short list", |steps| (4..=9).contains(&steps.len()));
    let mut from = 0;
    for part in ["Today", "1:1", "Close the meeting", "New task", "tick", "Inbox"] {
        let found = steps[from..].iter().position(|step| step.contains(part));
        from += found.unwrap_or_else(|| panic!("no step with {part:?} after the {from} first: {steps:?}"));
    }
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac188a_ac188b_the_tour_holds_a_one_to_one_finishes_a_task_and_empties_the_inbox_by_its_steps() {
    let s = store();
    let notes = || s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).count();
    assert!(notes() > 1, "there is something to empty");
    let web = s.serve(&[]);
    let film = walk("tour");
    let client = &mut film.begins(&s, web.address(), DAY);
    film.is_walked(client, "index.mdx", &page("index.mdx"));
    client.shows("Nothing is waiting");
    assert_eq!(notes(), 0, "the Inbox is empty");
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2026-12-24  held") && held.contains("2026-12-31  planned"), "{held}");
    let done = fs::read_dir(s.tasks_folder().join("done")).expect("the finished tasks").flatten();
    let done: Vec<String> = done.map(|task| fs::read_to_string(task.path()).expect("a task")).collect();
    assert!(done.len() == 1 && done[0].contains("Order the winter gloves"), "added, then finished: {done:?}");
}

#[test]
fn ac271i_the_first_store_is_made_by_the_steps_of_its_page_on_three_screens() {
    let film = walk(MAKES_A_STORE);
    let s = film.store();
    let web = s.serve(&[]);
    let client = &mut film.begins(&s, web.address(), film.opens_on());
    film.is_walked(client, FIRST_STORE, &page(FIRST_STORE));
    assert!(s.default_store().join(LOCKED_KEY).is_file(), "a password opens it");
    assert!(s.home().join(CLAUDE).join("SKILL.md").is_file(), "its agent is connected");
    assert!(s.timers().running().is_some(), "and the reminders are started");
}

#[test]
fn ac188b_a_video_goes_by_the_steps_of_its_page_and_every_video_has_a_walk() {
    let on_pages: BTreeSet<(String, String)> = pages()
        .into_iter()
        .flat_map(|name| {
            videos_of(&page(&name)).into_iter().map(|video| (video.to_owned(), name.clone())).collect::<Vec<_>>()
        })
        .collect();
    let walks = WALKS.map(|walk| walk.name);
    assert_eq!(
        on_pages.iter().map(|(video, _)| video.as_str()).collect::<Vec<_>>(),
        walks,
        "each video is a walk, on one page"
    );
    assert!(on_pages.contains(&("hold-a-one-to-one".to_owned(), ONE_TO_ONE.to_owned())), "{on_pages:?}");

    let wrapped = "1. Open **Today**, then\n**What\nchanged**.\n   - Not **Inbox**?\n2. Look.\n\n```\n3. **Code**\n```\n\n- **No step**\n";
    let named = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        steps_of(wrapped),
        [(1, named(&["Today", "What changed", "Inbox"])), (2, named(&[]))],
        "as a reader sees them"
    );

    let s = store();
    let web = s.serve(&[]);
    let film = walk("hold-a-one-to-one");
    let guide = page(ONE_TO_ONE);
    let client = &mut film.begins(&s, web.address(), DAY);
    let last = guide.lines().rfind(|line| line.starts_with("6. ")).expect("the last step");
    let unnamed = guide.replacen("5. Press **Close the meeting**.", "5. Close it.", 1);
    let walked = catch_unwind(AssertUnwindSafe(|| film.is_walked(client, ONE_TO_ONE, &unnamed)));
    let why = walked.expect_err("a step that names nothing").downcast::<String>().expect("why");
    assert!(why.contains(ONE_TO_ONE) && why.contains("step 5 names nothing"), "{why}");
    let one_more = guide.replacen(last, &format!("{last}\n7. Press **Juggle**."), 1);
    let walked = catch_unwind(AssertUnwindSafe(|| film.is_walked(client, ONE_TO_ONE, &one_more)));
    let why = walked.expect_err("a step the video does not take").downcast::<String>().expect("why");
    assert!(
        why.contains(ONE_TO_ONE) && why.contains("step 7, “Juggle”"),
        "it was walked to the last step, and one was left: {why}"
    );
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2026-12-24  held") && held.contains("2026-12-31  planned"), "{held}");
    assert!(is_there(&s, "resources/n-2cb487/2026-12-31-n-2cb487.md"));

    Site::built().opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    let shown = films(client);
    assert_eq!(shown[0].poster, "/pinax/videos/hold-a-one-to-one.png", "{}", shown[0].says);
    let around = script(
        "(() => {
            const at = document.querySelector('main video');
            const steps = [...document.querySelectorAll('main ol')].filter((list) => list.compareDocumentPosition(at) & Node.DOCUMENT_POSITION_FOLLOWING);
            return [steps.at(-1).querySelectorAll('li').length, at.nextElementSibling.innerText.startsWith('The next meeting')];
        })()",
    );
    client.has(around.called("where the picture was, under the steps"), json!([6, true]));
}

const FIRST_WALKED: &str = "guides/add-date-and-finish-tasks.mdx";

#[test]
fn ac188b_ac188d_a_walk_that_fails_says_its_page_and_step_and_leaves_no_site_to_publish() {
    let s = sandbox();
    let root = planted(&s, |root| {
        let guide = root.join("site/src/content/docs").join(FIRST_WALKED);
        let text = fs::read_to_string(&guide).expect("the guide");
        assert!(text.contains("**New task**"), "{text}");
        fs::write(&guide, text.replacen("**New task**", "**New**", 1)).expect("a piece of a name on the screen");
    });
    let to = s.root().join("site");
    let (code, said) = published(&root, &to);
    assert!(code.is_some_and(|code| code != 0), "{said}");
    assert!(said.contains(FIRST_WALKED) && said.contains("step 1, “New”"), "{said}");
    let made: Vec<_> = walkdir::WalkDir::new(&to).min_depth(1).into_iter().flatten().collect();
    assert!(
        made.is_empty() && !said.contains("-light-wide.png"),
        "nothing is drawn or built after it: {made:?}\n{said}"
    );
}

const RECORDER: &str = "#!/bin/sh
[ \"$1\" = --record ] || exit 0
mkdir -p \"$2\"
for walk in $WALKS; do echo film >\"$2/$walk.webm\"; done
";

#[test]
fn ac188d_what_is_published_holds_every_video_its_pages_show_or_is_no_site() {
    stays_though_it_opens_no_browser("it alone takes more than ten seconds of CPU, which the gate would wait for");
    let s = sandbox();
    let all = WALKS.map(|walk| walk.name);
    for (made, is_published) in [(&all[..], true), (&all[..1], false)] {
        let recorder = s.root().join("recorder");
        fs::write(&recorder, RECORDER.replace("$WALKS", &made.join(" "))).expect("what records");
        fs::set_permissions(&recorder, fs::Permissions::from_mode(0o755)).expect("its mode");
        let to = tempfile::tempdir_in(checkout().join("target")).expect("a folder beside the build's own");
        let to = to.path();
        let (code, said) = published_with(&recorder, &checkout(), to);
        assert_eq!(code == Some(0), is_published, "{made:?}: {said}");
        assert!(is_published || said.contains(all[1]), "it says which is missing: {said}");
        assert!(made.iter().all(|walk| !is_published || to.join(format!("videos/{walk}.webm")).is_file()), "{said}");
    }
}

const BLANK: &str = "<!doctype html><title>Blank</title><style>
    html { background: rgb(255 255 255) }
    body { margin: 0 }
    button, input { position: absolute; width: 80px; height: 40px; padding: 0; border: 0; outline: 0; background: none; color: transparent; caret-color: transparent }
</style>
<button aria-label=\"First\" style=\"left: 60px; top: 60px\"></button>
<button aria-label=\"Second\" style=\"left: 460px; top: 260px\"></button>
<label><input aria-label=\"Words\" style=\"left: 60px; top: 260px\"></label>
<script>
    const pressed = [], waits = [];
    let [last, drawn, undrawn] = [0, 0, 0];
    const begins = () => { last = drawn = performance.now(); undrawn = 0; };
    const draws = () => { const now = performance.now(); undrawn = Math.max(undrawn, now - drawn); drawn = now; requestAnimationFrame(draws); };
    requestAnimationFrame(draws);
    addEventListener('pointerdown', ({ target }) => {
        const now = performance.now();
        waits.push([now - last, Math.max(undrawn, now - drawn)]);
        begins();
        pressed.push(target.ariaLabel);
        document.documentElement.style.background = `rgb(255 255 ${255 - 15 * pressed.length})`;
    });
</script>";

const OPENS_THE_FILM: &str = "(async (at) => {
    const film = document.createElement('video');
    film.muted = true;
    film.src = URL.createObjectURL(await (await fetch(at, { cache: 'no-store' })).blob());
    await new Promise((ready, failed) => { film.oncanplaythrough = ready; film.onerror = () => failed(film.error.message); });
    globalThis.film = film;
    return { size: [film.videoWidth, film.videoHeight], sound: film.webkitAudioDecodedByteCount ?? 0, frames: Math.ceil(film.duration / 0.04) };
})";

const SEEN: &str = "(async (from, to) => {
    const film = globalThis.film;
    const [width, height] = [film.videoWidth, film.videoHeight];
    const pen = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true });
    const frames = [];
    for (let nth = from; nth < to; nth++) {
        film.currentTime = nth * 0.04;
        await new Promise((there) => { film.onseeked = there; });
        for (pen.clearRect(0, 0, width, height); pen.getImageData(0, 0, 1, 1).data[3] === 0; ) {
            await new Promise(requestAnimationFrame);
            pen.drawImage(film, 0, 0);
        }
        const { data } = pen.getImageData(0, 0, width, height);
        const box = [width, height, 0, 0];
        let [ink, brown] = [0, 0];
        for (let i = 0; i < data.length; i += 4) {
            if (Math.min(data[i], data[i + 1], data[i + 2]) > 200) continue;
            const [x, y] = [(i / 4) % width, Math.floor(i / 4 / width)];
            ink++;
            if (data[i] - data[i + 1] > 20) brown++;
            box[0] = Math.min(box[0], x); box[1] = Math.min(box[1], y); box[2] = Math.max(box[2], x); box[3] = Math.max(box[3], y);
        }
        frames.push(ink ? [...box, brown, Math.round((255 - data[data.length - 2]) / 15)] : null);
    }
    return frames;
})";

const A_SECOND: u64 = 25;

const FILMS_AT_MOST: usize = 5;

const A_PRESS_COMES_BY: f64 = 1300.0;

const THE_POINTER_RESTS: f64 = 100.0;

fn a_film(client: &mut Client, folder: &Path) -> (Vec<Option<[f64; 6]>>, Vec<[f64; 2]>) {
    client.goto("https://blank.example/");
    client.records(&folder.join("film.webm"), |client| {
        client.does("begins()");
        client.presses("button", "First");
        client.presses("button", "Second");
        client.writes("Words", "typed", None);
        client
            .has("[pressed.join(' '), document.querySelector('input').value]", json!(["First Second Words", "typed"]));
    });
    let waits = client
        .waits_for("waits", "of three presses", |waits: &Value| waits.as_array().is_some_and(|all| all.len() == 3));
    #[expect(clippy::disallowed_methods, reason = "it reads the film, a file that is done, and not the page")]
    let film = client.eval(&format!("({OPENS_THE_FILM})('film.webm')"));
    assert_eq!(
        (&film["size"], &film["sound"]),
        (&json!([640, 400]), &json!(0)),
        "as large as the window, and with no sound"
    );
    let end = film["frames"].as_u64().expect("how many frames");
    let mut frames = Vec::new();
    for from in (0..end).step_by(A_SECOND as usize) {
        #[expect(clippy::disallowed_methods, reason = "it reads the film, a file that is done, and not the page")]
        let second = client.eval(&format!("({SEEN})({from}, {})", end.min(from + A_SECOND)));
        frames.extend(serde_json::from_value::<Vec<Option<[f64; 6]>>>(second).expect("the frames"));
    }
    (frames, serde_json::from_value(waits).expect("how long each press was waited for"))
}

fn is_marked(frame: &[f64; 6]) -> bool {
    frame[4] > 40.0
}

fn shows_each_press(frames: Vec<Option<[f64; 6]>>, waits: &[[f64; 2]]) -> Result<Vec<String>, String> {
    let holds = |it_does: bool, what: &str| if it_does { Ok(()) } else { Err(what.to_owned()) };
    let mut taken_by_a_slow_machine = Vec::new();
    let mut holds_but_for = |was_slow: bool, it_does: bool, what: &str| {
        taken_by_a_slow_machine.extend((was_slow && !it_does).then(|| what.to_owned()));
        holds(it_does || was_slow, what)
    };
    holds(frames.len() > 60 && frames.iter().all(Option::is_some), "the pointer is there throughout")?;
    let frames: Vec<[f64; 6]> = frames.into_iter().flatten().collect();
    let is_small = |[left, top, right, bottom, ..]: &[f64; 6]| right - left < 60.0 && bottom - top < 60.0;
    holds(frames.iter().all(is_small), "only the pointer, and the mark under it")?;
    let is_at = |frame: &[f64; 6], (x, y): (f64, f64)| {
        frame[0] <= x + 6.0 && frame[2] >= x - 6.0 && frame[1] <= y + 6.0 && frame[3] >= y - 6.0
    };
    let places = [("First", (100.0, 80.0)), ("Second", (500.0, 280.0)), ("Words", (100.0, 280.0))];
    for (pressed, ((what, place), [waited, undrawn])) in places.into_iter().zip(waits).enumerate() {
        let was_late = *waited > A_PRESS_COMES_BY;
        let before: Vec<&[f64; 6]> = frames.iter().filter(|frame| frame[5] == pressed as f64).collect();
        let marked = before.iter().position(|frame| is_marked(frame)).ok_or_else(|| format!("{what} is marked"))?;
        let has_come = before[..marked].iter().any(|frame| is_at(frame, place));
        holds_but_for(
            was_late || *undrawn > THE_POINTER_RESTS,
            has_come,
            &format!("the pointer comes to {what} before the mark"),
        )?;
        let has_the_pointer = |frame: &[f64; 6]| is_at(frame, place) && frame[3] >= place.1 + 20.0;
        let marks_it_alone = before.iter().filter(|frame| is_marked(frame)).all(|frame| has_the_pointer(frame));
        holds(marks_it_alone, &format!("{what} alone is marked, under the pointer"))?;
        let last_marked = frames.iter().rposition(|frame| frame[5] == pressed as f64 && is_marked(frame));
        let last_marked = last_marked.ok_or_else(|| format!("{what} is marked"))?;
        let to_the_press = frames[last_marked..].iter().position(|frame| frame[5] > pressed as f64);
        let to_the_press = to_the_press.ok_or_else(|| format!("{what} is pressed after its mark"))?;
        holds_but_for(
            was_late,
            to_the_press <= 8,
            &format!("{what} is marked as it is pressed, not {to_the_press} frames before"),
        )?;
        let is_away = |frame: &&&[f64; 6]| places.iter().all(|(_, place)| !is_at(frame, *place));
        holds(before.iter().filter(is_away).count() > 0, &format!("the pointer is seen on its way to {what}"))?;
    }
    let is_marked_late = frames.iter().any(|frame| frame[5] == 3.0 && is_marked(frame));
    holds(!is_marked_late, "nothing is marked once all is pressed")?;
    Ok(taken_by_a_slow_machine)
}

#[test]
fn ac188c_a_recording_shows_the_pointer_go_to_what_is_pressed_a_mark_there_and_nothing_else() {
    let s = sandbox();
    let folder = s.root().join("blank");
    fs::create_dir_all(&folder).expect("a folder");
    fs::write(folder.join("index.html"), BLANK).expect("a page with nothing to see");
    let client = &mut s.client();
    client.open_as("about:blank", "light", (640, 400));
    client.is_answered_from("https://blank.example", "/", &folder);
    let mut lacks = Vec::new();
    for _ in 0..FILMS_AT_MOST {
        let (frames, waits) = a_film(client, &folder);
        match shows_each_press(frames.clone(), &waits) {
            Ok(taken) if taken.is_empty() => return,
            Ok(taken) => lacks.push(format!("{taken:?}: {waits:?}")),
            Err(what) => panic!("{what}: {frames:?}, each press waited for {waits:?}"),
        }
    }
    panic!("none of {FILMS_AT_MOST} films shows all it should, each made on a slow machine: {lacks:#?}");
}
