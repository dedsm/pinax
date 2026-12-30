use pinax_spec::web_checked::{features, lints, typed};
use pinax_spec::{Run, Sandbox, checkout};

fn judged() -> Run {
    let s = Sandbox::new();
    s.plant("web");
    typed(&s);
    let script = checkout().join("scripts/check.d/web");
    assert!(script.is_file(), "expected the app's check at {}", script.display());
    s.tool_in(&script, &s.store(), &[s.store().to_str().expect("UTF-8")])
}

const PLANTED: [(&str, &[usize]); 17] = [
    ("screens/plain-control.tsx", &[3, 4, 5, 6]),
    ("screens/inline-style.tsx", &[3]),
    ("screens/values.module.css", &[2, 3, 4, 5, 6]),
    ("screens/system.module.css", &[1, 3]),
    ("screens/system.tsx", &[1, 2, 3]),
    ("ui/deprecated.tsx", &[1, 2, 3]),
    ("ui/experimental.tsx", &[1, 2, 3]),
    ("ui/recorded.tsx", &[4, 6, 8]),
    ("screens/clock.ts", &[1, 2, 3, 4, 5]),
    ("screens/storage.ts", &[1, 2, 3, 4]),
    ("screens/network.ts", &[1, 2, 3, 4, 5]),
    ("screens/address.ts", &[1, 2, 3, 4, 5, 6]),
    ("network.ts", &[1]),
    ("screens/comment.tsx", &[1, 4, 8, 9]),
    ("screens/switched-off.tsx", &[1, 2]),
    ("screens/switched-off.module.css", &[1, 3]),
    ("screens/markup.tsx", &[1]),
];

fn refused(run: &Run) -> Vec<(String, usize)> {
    let said = format!("{}{}", run.stdout, run.stderr);
    let mut found: Vec<(String, usize)> = said
        .lines()
        .filter_map(|line| line.split_once("web/src/")?.1.split_once(':'))
        .filter_map(|(file, rest)| Some((file.to_owned(), rest.split(':').next()?.parse().ok()?)))
        .collect();
    found.sort();
    found.dedup();
    found
}

#[test]
fn ac120f_ac189d_each_planted_break_is_refused_at_its_file_and_line_and_nothing_else_is() {
    let run = judged().code(1);
    let found = refused(&run);
    let mut planted: Vec<(String, usize)> =
        PLANTED.iter().flat_map(|(file, lines)| lines.iter().map(|line| ((*file).to_owned(), *line))).collect();
    planted.sort();
    assert_eq!(found, planted, "{}{}", run.stdout, run.stderr);
    let said = format!("{}{}", run.stdout, run.stderr);
    assert!(said.contains("web/src/history.ts"), "expected the one file that may reach the address, named: {said}");
}

#[test]
fn ac187b_a_key_read_or_told_outside_the_app_s_one_list_of_shortcuts_fails_the_check() {
    let s = features();
    let reads = [
        "export const isSave = (event: KeyboardEvent) => event.key === 's'",
        "export const isSaved = ({ key }: KeyboardEvent) => key === 's'",
        "export const isAt = (event: KeyboardEvent) => event.code === 'KeyS'",
        "export function isOld(event: KeyboardEvent) {",
        "  const { keyCode } = event",
        "  return keyCode === 83 || event.which === 83",
        "}",
        "export const Told = () => <p aria-keyshortcuts=\"s\">Save</p>",
        "export const Braced = () => <p aria-keyshortcuts={'s'}>Save</p>",
        "export const Made = ({ at }: { at: string }) => <p aria-keyshortcuts={`${at}`}>Save</p>",
        "export const Mixed = ({ toldOf }: { toldOf: () => string }) => <p aria-keyshortcuts={`s ${toldOf()}`}>Save</p>",
        "export const isHeld = (event: KeyboardEvent) => event.ctrlKey && !event.repeat",
    ];
    s.write("web/src/features/find/keys.tsx", &(reads.join("\n") + "\n"));
    let others =
        ["app.tsx", "clock.ts", "history.ts", "network.ts", "shared/frame/keys.ts", "storage.ts", "ui/keys.ts"];
    let otherwise = "export const isAny = (e: React.KeyboardEvent) =>\n  e.key === 's' ||\n  e.nativeEvent.key === 's' ||\n  e['key'] === 's'\n";
    for file in others {
        s.write(&format!("web/src/{file}"), otherwise);
    }
    let by_the_library = ["features/find/matches.ts", "ui/matches.ts"];
    for file in by_the_library {
        s.write(&format!("web/src/{file}"), "import { tinykeys } from 'tinykeys'\n\nexport const all = tinykeys\n");
    }
    let run = lints(&s).code(1);
    let mut planted: Vec<(String, usize)> =
        [1, 2, 3, 5, 6, 8, 9, 10, 11].map(|line| ("features/find/keys.tsx".to_owned(), line)).into();
    planted.extend(others.iter().flat_map(|file| [2, 3, 4].map(|line| ((*file).to_owned(), line))));
    planted.extend(by_the_library.map(|file| (file.to_owned(), 1)));
    planted.sort();
    let said = format!("{}{}", run.stdout, run.stderr);
    assert_eq!(refused(&run), planted, "{said}");
    assert!(said.contains("web/src/shared/shortcuts.ts"), "expected the one file that may read a key, named: {said}");
}

const HOOKS: [&str; 24] = [
    "import { useEffect, useState } from 'react'",
    "",
    "export const useUnderACondition = (isOpen: boolean) => {",
    "  if (isOpen) {",
    "    useState(0)",
    "  }",
    "}",
    "",
    "export const useAfterAnEnd = (isOpen: boolean) => {",
    "  if (isOpen) return",
    "  useState(0)",
    "}",
    "",
    "export const useWhatItLeavesOut = (title: string, says: (what: string) => void) => {",
    "  useEffect(() => {",
    "    says(title)",
    "  }, [says])",
    "}",
    "",
    "export const useWhatItNames = (title: string, says: (what: string) => void) => {",
    "  const [isOpen] = useState(true)",
    "  useEffect(() => {",
    "    if (isOpen) says(title)",
    "  }, [isOpen, says, title])",
];

const PROMISES: [&str; 20] = [
    "const saved = async (what: string): Promise<string> => what",
    "",
    "export const forgets = () => {",
    "  saved('the day')",
    "}",
    "",
    "export const chains = () => {",
    "  saved('the day').then((what) => what.length)",
    "}",
    "",
    "export const waits = async () => {",
    "  await saved('the day')",
    "}",
    "",
    "export const handles = () => {",
    "  saved('the day').catch(() => undefined)",
    "}",
    "",
    "export const letsGo = () => {",
    "  void saved('the day')",
];

#[test]
fn ac214d_a_hook_under_a_condition_an_effect_that_leaves_something_out_and_a_promise_nobody_waits_for_are_refused() {
    let s = features();
    let whole = |lines: &[&str]| lines.join("\n") + "\n}\n";
    s.write("web/src/features/find/hooks.ts", &whole(&HOOKS));
    s.write("web/src/features/find/promises.ts", &whole(&PROMISES));
    let component = [
        "import { useEffect, useState } from 'react'",
        "",
        "const saved = async () => 1",
        "",
        "export const Boat = ({ title, says }: { title: string; says: (what: string) => void }) => {",
        "  useEffect(() => {",
        "    says(title)",
        "    saved()",
        "  }, [says])",
        "  if (title) useState(0)",
        "  return <p>{title}</p>",
    ];
    s.write("web/src/features/find/boat.tsx", &whole(&component));
    let switched = "// eslint-disable-next-line @typescript-eslint/no-floating-promises -- it is let go\n";
    s.write("web/src/shared/let-off.ts", &format!("export const saved = async () => 1\n{switched}saved()\n"));
    let run = lints(&s).code(1);
    let said = format!("{}{}", run.stdout, run.stderr);
    let planted: Vec<(String, usize)> = [
        ("features/find/boat.tsx", 8),
        ("features/find/boat.tsx", 9),
        ("features/find/boat.tsx", 10),
        ("features/find/hooks.ts", 5),
        ("features/find/hooks.ts", 11),
        ("features/find/hooks.ts", 17),
        ("features/find/promises.ts", 4),
        ("features/find/promises.ts", 8),
        ("shared/let-off.ts", 2),
        ("shared/let-off.ts", 3),
    ]
    .map(|(file, line)| (file.to_owned(), line))
    .into();
    assert_eq!(refused(&run), planted, "{said}");
    for (line, rule) in [(5, "rules-of-hooks"), (17, "exhaustive-deps")] {
        let named = said.lines().any(|l| l.contains(&format!("hooks.ts:{line}:")) && l.contains(rule));
        assert!(named, "expected line {line} refused by {rule}: {said}");
    }
}

const THEMES: &str = "node_modules/@primer/primitives/dist/css/functional/themes";

const PRIMER: [&str; 2] = [
    "--bgColor-default: #ffffff; --fgColor-muted: #59636e; --fgColor-accent: #0969da; --fgColor-danger: #d1242f;",
    "--bgColor-default: #0d1117; --fgColor-muted: #9198a1; --fgColor-accent: #4493f8; --fgColor-danger: #f85149;",
];

const OTHERS: &str = "--bgColor-success-emphasis: #1f883d; --button-primary-bgColor-rest: var(--bgColor-success-emphasis); \
                      --ansi-blue: #0969da; --ansi-white: #59636e; --fgColor-done: #8250df; --bgColor-danger-muted: #ffebe9; --shadow: 0 1px 2px 0 #1f232808;";

fn primer(s: &Sandbox, app: &str, with: &str) {
    for (scheme, colours) in ["light", "dark"].into_iter().zip(PRIMER) {
        s.write(&format!("{app}/{THEMES}/{scheme}.css"), &format!(":root {{ {colours} {OTHERS} {with} }}\n"));
    }
}

fn makes(s: &Sandbox, check: &str, args: &[&str]) -> Run {
    let root = s.store();
    let args = [args, &[root.to_str().expect("UTF-8")]].concat();
    let script = checkout().join("scripts/check.d").join(check);
    assert!(script.is_file(), "expected the check at {}", script.display());
    s.tool_in(&script, &root, &args)
}

fn named<const N: usize>(run: &Run, made: [&str; N]) -> [bool; N] {
    made.map(|file| run.stderr.lines().any(|line| line.contains(file)))
}

#[test]
fn ac223d_the_colours_are_made_from_the_primer_in_use_and_a_file_out_of_step_is_refused() {
    let s = Sandbox::new();
    let made = ["web/src/ui/colours.css", "site/src/styles/colours.css", "site/src/styles/code.json"];
    for file in made {
        s.write(file, "");
    }
    for app in ["web", "site"] {
        primer(&s, app, "");
    }
    assert_eq!(named(&makes(&s, "colours", &[]).code(1), made), [true; 3], "nothing is made yet");
    makes(&s, "colours", &["--write"]).code(0);
    makes(&s, "colours", &[]).code(0);
    for file in &made[..2] {
        let css = s.read(file);
        for name in ["--bgColor-default", "--fgColor-muted", "--button-primary-bgColor-rest"] {
            assert!(css.matches(&format!("{name}: #")).count() >= 2, "{name} in both schemes of {file}: {css}");
        }
        for (kept, why) in [("danger", "red"), ("done", "purple"), ("ansi", "a program's"), ("success", "a status")] {
            assert!(!css.contains(kept), "{why} stays Primer's in {file}: {css}");
        }
        assert!(css.contains("--shadow: 0 1px 2px 0 #") && !css.contains("#1f2328"), "within a longer value: {css}");
        for approved in ["#fffffb", "#676155", "#88461c", "#160f09", "#9d958e", "#e5a37b"] {
            assert!(css.contains(approved), "{approved} in {file}: {css}");
        }
    }
    let code: serde_json::Value = serde_json::from_str(&s.read(made[2])).expect("what each colour of code becomes");
    assert_eq!((&code["light"]["#0969da"], &code["dark"]["#4493f8"]), (&"#88461c".into(), &"#e5a37b".into()));
    assert!(code["light"].get("#1f883d").is_none(), "a green of code is no main button's: {code}");

    primer(&s, "site", "--new-bgColor: #54aeff;");
    let run = makes(&s, "colours", &[]).code(1);
    assert_eq!(named(&run, made), [false, true, true], "another Primer for the site: {}", run.stderr);
    assert!(run.stderr.contains("scripts/dev conform colours --write"), "what makes it again: {}", run.stderr);
    makes(&s, "colours", &["--write"]).code(0);
    assert!(s.read(made[1]).contains("--new-bgColor: #"), "a new colour is made too");
    s.write(made[0], &s.read(made[0]).replace("#fffffb", "#ffffff"));
    let run = makes(&s, "colours", &[]).code(1);
    assert_eq!(named(&run, made), [true, false, false], "by hand: {}", run.stderr);
}

#[test]
fn ac223c_an_icon_out_of_step_with_the_approved_one_is_refused() {
    let s = Sandbox::new();
    let made = ["web/src/ui/icon.svg", "site/public/favicon.svg", "app/setup/pinax.svg"];
    let approved = ["<svg/>", "<svg/>", "<svg id=\"whole\"/>"];
    s.write("docs/design/web-app/app-icon-small.svg", approved[0]);
    s.write("docs/design/web-app/app-icon.svg", approved[2]);
    for (another, held) in [(0, "<svg></svg>"), (1, "<svg></svg>"), (2, "<svg></svg>"), (2, approved[0])] {
        for (one, icon) in made.iter().enumerate() {
            s.write(icon, if one == another { held } else { approved[one] });
        }
        let run = makes(&s, "icon", &[]).code(1);
        assert_eq!(named(&run, made), [0, 1, 2].map(|one| one == another), "{}", run.stderr);
        assert!(run.stderr.contains("scripts/dev conform icon --write"), "what makes it again: {}", run.stderr);
    }
    makes(&s, "icon", &["--write"]).code(0);
    makes(&s, "icon", &[]).code(0);
    assert_eq!(made.map(|icon| s.read(icon)), approved);
}
