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
