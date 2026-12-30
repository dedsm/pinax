use crate::Sandbox;

pub const DAY: &str = "2026-12-09";

pub fn page(title: &str, kind: &str, status: &str, created: &str, fields: &[(&str, &str)]) -> String {
    let mut lines: Vec<(String, String)> = [
        ("title", title),
        ("kind", kind),
        ("status", status),
        ("owner", "me"),
        ("created", created),
        ("updated", created),
        ("verified", created),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    if status == "active" {
        lines.push(("started".to_owned(), created.to_owned()));
    }
    for (key, value) in fields {
        match lines.iter_mut().find(|(k, _)| k == key) {
            Some(line) => line.1 = (*value).to_owned(),
            None => lines.push(((*key).to_owned(), (*value).to_owned())),
        }
    }
    let body: Vec<String> = lines
        .into_iter()
        .map(|(k, v)| if v.starts_with("[[") { format!("{k}: \"{v}\"") } else { format!("{k}: {v}") })
        .collect();
    format!("---\n{}\n---\n\n# {title}\n", body.join("\n"))
}

pub fn project(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "project", "active", "2026-12-01", fields)
}

pub fn clean_store(now: &str) -> Sandbox {
    let s = Sandbox::new().at(now);
    s.built_once("clean", build_clean_store);
    s
}

pub fn build_clean_store(s: &Sandbox) {
    s.crypt_store();
    s.write("index.md", "# Index\n");
    s.write("PERSONAL.md", "");
    s.manual();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-12-01", "store");
    s.install_hooks();
}

impl Sandbox {
    #[track_caller]
    pub fn day(&self, args: &[&str]) -> serde_json::Value {
        let mut argv = vec!["day", "--json"];
        argv.extend_from_slice(args);
        self.pinax(&argv).ok().json()
    }
}
