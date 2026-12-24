use pinax_spec::{Run, Sandbox, checkout};

fn judged() -> Run {
    let s = Sandbox::new();
    s.plant("web");
    let script = checkout().join("scripts/check.d/web");
    assert!(script.is_file(), "expected the app's check at {}", script.display());
    s.tool_in(&script, &s.store(), &[s.store().to_str().expect("UTF-8")])
}

const PLANTED: [(&str, &[usize]); 15] = [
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
    ("screens/comment.tsx", &[1, 4, 8, 9]),
    ("screens/switched-off.tsx", &[1, 2]),
    ("screens/switched-off.module.css", &[1, 3]),
    ("screens/markup.tsx", &[1]),
];

#[test]
fn ac120f_each_planted_break_is_refused_at_its_file_and_line_and_nothing_else_is() {
    let run = judged().code(1);
    let said = format!("{}{}", run.stdout, run.stderr);
    let mut found: Vec<(String, usize)> = said
        .lines()
        .filter_map(|line| line.split_once("web/src/")?.1.split_once(':'))
        .filter_map(|(file, rest)| Some((file.to_owned(), rest.split(':').next()?.parse().ok()?)))
        .collect();
    found.sort();
    found.dedup();
    let mut planted: Vec<(String, usize)> =
        PLANTED.iter().flat_map(|(file, lines)| lines.iter().map(|line| ((*file).to_owned(), *line))).collect();
    planted.sort();
    assert_eq!(found, planted, "{said}");
}
