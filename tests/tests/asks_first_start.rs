use std::fs;

use pinax_spec::Sandbox;
use serde_json::json;

#[test]
fn ac238e_a_copy_of_the_key_is_never_saved_inside_the_store_it_opens() {
    let s = Sandbox::with_nothing_yet();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let made = asking.post("/api/start/make", &json!({"place": s.store(), "who": null, "opens": "file"}));
    assert!(made["made"]["place"].is_string(), "{made}");
    fs::create_dir(s.store().join(".git-crypt")).expect("the folder a GPG key would make");
    let mut copied = |to| asking.post("/api/start/copy", &json!({"to": to, "replaces": false}));
    for place in [".git-crypt", "", ".git-crypt/mine.key", "people/../pinax.key", ".git/pinax.key"] {
        let said = copied(s.store().join(place));
        assert!(said["unwritten"].as_str().is_some_and(|why| why.contains("is inside your brain")), "{place}: {said}");
    }
    let changed = s.git(&["status", "--porcelain", "--ignored"]).ok().stdout;
    assert_eq!(changed, "", "nothing was written there");
    assert!(!s.store().join(".git/pinax.key").exists());
    let said = copied(s.home());
    assert_eq!(said["whole"]["at"], "~/pinax.key", "{said}");
}
