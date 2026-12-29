use crate::{Run, Sandbox, checkout};

pub const TYPES: &str = "web/tsconfig.json";

pub fn typed(s: &Sandbox) {
    let how = std::fs::read_to_string(checkout().join(TYPES)).expect("the app's tsconfig.json reads");
    s.write(TYPES, &how);
}

pub const ROWS: [&[&str]; 6] = [
    &["day", "changed"],
    &["page"],
    &["meetings", "reviews", "lists", "inbox"],
    &["tasks"],
    &["work"],
    &["sessions", "find"],
];

pub fn uses(from: &str, name: &str) -> String {
    format!("import {{ {name} }} from '{from}'\n\nexport const used = [{name}]\n")
}

pub fn features() -> Sandbox {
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

pub fn pairs() -> Vec<(usize, usize, (&'static str, &'static str))> {
    let placed: Vec<(usize, &str)> =
        ROWS.iter().enumerate().flat_map(|(at, row)| row.iter().map(move |name| (at, *name))).collect();
    let every = placed.iter().flat_map(|(row, user)| placed.iter().map(move |(at, used)| (*row, *at, (*user, *used))));
    every.filter(|(_, _, (user, used))| user != used).collect()
}

pub fn lints(s: &Sandbox) -> Run {
    s.tool_in(&checkout().join("scripts/check.d/web"), &s.store(), &[s.store().to_str().expect("UTF-8")])
}
