use std::collections::BTreeSet;

use pinax_spec::{Run, Sandbox, checkout};

const TYPES: &str = "web/tsconfig.json";

fn typed(s: &Sandbox) {
    let how = std::fs::read_to_string(checkout().join(TYPES)).expect("the app's tsconfig.json reads");
    s.write(TYPES, &how);
}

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

const ROWS: [&[&str]; 6] = [
    &["day", "changed"],
    &["page"],
    &["meetings", "reviews", "lists", "inbox"],
    &["tasks"],
    &["work"],
    &["sessions", "find"],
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

fn uses(from: &str, name: &str) -> String {
    format!("import {{ {name} }} from '{from}'\n\nexport const used = [{name}]\n")
}

fn features() -> Sandbox {
    let s = Sandbox::new();
    typed(&s);
    let app = |file: &str, text: &str| s.write(&format!("web/src/{file}"), text);
    let names: Vec<&str> = ROWS.concat();
    for name in &names {
        app(&format!("features/{name}/index.ts"), &format!("export {{ {name} }} from './own'\n"));
        app(&format!("features/{name}/own.ts"), &format!("export const {name} = '{name}'\n"));
    }
    for (row, used, name) in pairs() {
        if used > row {
            app(&format!("features/{}/uses-{}.ts", name.0, name.1), &uses(&format!("../{}", name.1), name.1));
        }
    }
    let every: String = names.iter().map(|name| format!("import {{ {name} }} from './features/{name}'\n")).collect();
    app("app.tsx", &format!("{every}\nexport const all = [{}]\n", names.join(", ")));
    app("features/day/draws.ts", &uses("../../shared/text/piece", "piece"));
    app("shared/text/piece.ts", "import { mark } from './mark'\n\nexport const piece = (): unknown => mark\n");
    app("shared/text/mark.ts", "import { piece } from './piece'\n\nexport const mark = (): unknown => piece\n");
    app("shared/text/piece.module.css", ".Piece {\n  margin: 0;\n}\n");
    s
}

fn pairs() -> Vec<(usize, usize, (&'static str, &'static str))> {
    let placed: Vec<(usize, &str)> =
        ROWS.iter().enumerate().flat_map(|(at, row)| row.iter().map(move |name| (at, *name))).collect();
    let every = placed.iter().flat_map(|(row, user)| placed.iter().map(move |(at, used)| (*row, *at, (*user, *used))));
    every.filter(|(_, _, (user, used))| user != used).collect()
}

fn lints(s: &Sandbox) -> Run {
    s.tool_in(&checkout().join("scripts/check.d/web"), &s.store(), &[s.store().to_str().expect("UTF-8")])
}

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
