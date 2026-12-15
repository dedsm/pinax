//! The frontmatter codec's grammar (notes §1.1): brain's quirk cases, each as brain reads and writes it, and proptest
//! round trips over generated frontmatter. The binary shows the codec only through `normalize`; this is the rest.

use pinax_pages::frontmatter::{parse, serialize};
use pinax_pages::page::{Reject, Value};
use proptest::prelude::*;

fn text(s: &str) -> Value {
    Value::Text(s.to_owned())
}

fn list(items: &[&str]) -> Value {
    Value::List(items.iter().map(|s| (*s).to_owned()).collect())
}

/// The page's fields, in its order.
fn fields(src: &str) -> Vec<(String, Value)> {
    let page = parse(src).expect("frontmatter");
    page.order().iter().map(|k| (k.clone(), page.get(k).cloned().expect("a value"))).collect()
}

/// `src` read and written back.
fn rewritten(src: &str) -> String {
    serialize(&parse(src).expect("frontmatter"))
}

// ------------------------------------------------------------------ where frontmatter is

#[test]
fn frontmatter_starts_with_the_fence_and_a_newline() {
    assert!(parse("# body\n").is_none());
    assert!(parse("---\r\ntitle: T\r\n---\r\n").is_none());
    assert!(parse(" ---\ntitle: T\n---\n").is_none());
    assert!(parse("---\ntitle: T\nnever closed\n").is_none());
    assert!(parse("").is_none());
}

#[test]
fn a_longer_fence_closes_it_too() {
    // brain's `find("\n---", 3)`: `----` matches, and its last dash starts the body.
    let page = parse("---\na: 1\n----\nbody\n").expect("frontmatter");
    assert_eq!(page.get("a"), Some(&text("1")));
    assert_eq!(page.body(), "-\nbody\n");
    assert_eq!(rewritten("---\na: 1\n---x\nbody\n"), "---\na: 1\n---\n\nx\nbody\n");
}

#[test]
fn empty_frontmatter_is_frontmatter() {
    let page = parse("---\n---\nbody\n").expect("frontmatter");
    assert!(page.order().is_empty());
    assert_eq!(page.body(), "body\n");
    assert_eq!(serialize(&page), "---\n---\n\nbody\n");
}

#[test]
fn the_body_keeps_one_blank_line() {
    assert_eq!(rewritten("---\na: 1\n---\nbody"), "---\na: 1\n---\n\nbody");
    assert_eq!(rewritten("---\na: 1\n---\n\nbody"), "---\na: 1\n---\n\nbody");
    assert_eq!(rewritten("---\na: 1\n---\n\n\nbody"), "---\na: 1\n---\n\n\nbody");
    assert_eq!(rewritten("---\na: 1\n---"), "---\na: 1\n---\n\n");
}

// ------------------------------------------------------------------ lines

#[test]
fn a_key_is_letters_digits_dashes_and_underscores() {
    assert_eq!(
        fields("---\nmy-key: v\nk_2: w\nx:y\nz:\t t\n---\n"),
        [("my-key".into(), text("v")), ("k_2".into(), text("w")), ("x".into(), text("y")), ("z".into(), text("t"))]
    );
}

#[test]
fn frontmatter_lines_nothing_could_read() {
    // brain's test_fast_fields Rejects cases.
    let page = parse(
        "---\ntitle: T\nkind: project\nstatus: active\ntags: [a,\n  b]\nstray line without a colon\n  - orphan item\n\
         owner: me\n---\n\nbody\n",
    )
    .expect("frontmatter");
    let rejects: Vec<(usize, &str)> =
        page.rejects().iter().map(|Reject { line, text }| (*line, text.as_str())).collect();
    assert_eq!(rejects, [(6, "  b]"), (7, "stray line without a colon"), (8, "  - orphan item")]);
    assert_eq!(page.get("tags"), Some(&text("[a,")));
    let page = parse(
        "---\ntitle: T\n# a comment\n\nkind: project\ntags:\n  - a\n  - b\nlinks: []\nnext: \"do: it\"\n---\n\n\
         - not frontmatter\n",
    )
    .expect("frontmatter");
    assert!(page.rejects().is_empty());
    assert_eq!(page.get("next"), Some(&text("do: it")));
    assert_eq!(page.key_line("kind"), Some(5));
    assert_eq!(page.key_line("links"), Some(9));
}

#[test]
fn a_key_held_twice_has_its_last_value_written_twice() {
    let page = parse("---\nmood: a\ntitle: T\nmood: b\n---\n").expect("frontmatter");
    assert_eq!(page.get("mood"), Some(&text("b")));
    assert_eq!(page.key_line("mood"), Some(2));
    assert_eq!(serialize(&page), "---\ntitle: T\nmood: b\nmood: b\n---\n\n");
}

// ------------------------------------------------------------------ values

#[test]
fn lists_inline_and_in_blocks() {
    assert_eq!(
        fields("---\na: [x, 'y', \"z\"]\nb: []\nc:\n  - one\n  -   'two' \n-\tthree\nd: [ ]\ne: [x,]\n---\n"),
        [
            ("a".into(), list(&["x", "y", "z"])),
            ("b".into(), list(&[])),
            ("c".into(), list(&["one", "two", "three"])),
            ("d".into(), list(&[])),
            ("e".into(), list(&["x", ""])),
        ]
    );
}

#[test]
fn tags_of_one_empty_item_read_back_empty() {
    // `tags` is written inline, and `[""]` comes out as `[]`.
    let page = parse("---\ntags:\n  - \"\"\n---\n").expect("frontmatter");
    assert_eq!(page.get("tags"), Some(&list(&[""])));
    assert_eq!(serialize(&page), "---\ntags: []\n---\n\n");
}

#[test]
fn an_inline_list_splits_on_every_comma() {
    assert_eq!(fields("---\ntags: [\"a, b\", c]\n---\n"), [("tags".into(), list(&["\"a", "b\"", "c"]))]);
}

#[test]
fn a_block_item_is_taken_after_its_first_dash() {
    assert_eq!(fields("---\nrepos:\n  - a-b - c\n---\n"), [("repos".into(), list(&["a-b - c"]))]);
}

#[test]
fn a_value_in_brackets_with_space_after_is_text() {
    assert_eq!(fields("---\na: [x] \n---\n"), [("a".into(), text("[x]"))]);
}

#[test]
fn quotes_come_off_only_in_matching_pairs_with_no_escapes() {
    assert_eq!(
        fields("---\na: \"x\"\nb: 'y'\nc: \"z'\nd: \"q\\\"\"\ne: \"\"\nf: say \"hi\"\n---\n"),
        [
            ("a".into(), text("x")),
            ("b".into(), text("y")),
            ("c".into(), text("\"z'")),
            ("d".into(), text("q\\\"")),
            ("e".into(), text("")),
            ("f".into(), text("say \"hi\"")),
        ]
    );
}

#[test]
fn values_are_written_quoted_as_brain_quotes_them() {
    let src = "---\nnext: \" x \"\nsummary: say \"hi\": now\ntitle: say \"hi\"\nowner: '@me'\nsource: a#b\n\
               tags: [\"#t\", b:c, plain]\nlinks:\n  - \"https://x\"\n  - y\nrepos: []\n---\n";
    assert_eq!(
        rewritten(src),
        "---\ntitle: say \"hi\"\nnext: \" x \"\nowner: \"@me\"\nsummary: \"say \"hi\": now\"\nsource: a#b\n\
         repos: []\ntags: [\"#t\", \"b:c\", plain]\nlinks:\n  - \"https://x\"\n  - y\n---\n\n"
    );
}

#[test]
fn known_fields_come_in_the_registry_s_order_then_the_others_in_the_page_s() {
    let src = "---\nzeta: 1\nlinks: []\ntags: [t]\ntitle: T\nalpha: 2\nstatus: active\nkind: project\n---\n";
    assert_eq!(
        rewritten(src),
        "---\ntitle: T\nkind: project\nstatus: active\ntags: [t]\nlinks: []\nzeta: 1\nalpha: 2\n---\n\n"
    );
}

#[test]
fn comments_and_unread_lines_are_dropped_on_a_rewrite() {
    assert_eq!(rewritten("---\n# c\ntitle: T\n  # indented\nnonsense\n---\nb\n"), "---\ntitle: T\n---\n\nb\n");
}

#[test]
fn python_whitespace_is_whitespace() {
    // `\x1c`..`\x1f` are whitespace to Python's `strip` and `\s`, not to Rust's `char::is_whitespace`.
    assert_eq!(fields("---\na:\x1cv\x1f\n---\n"), [("a".into(), text("v"))]);
    assert_eq!(fields("---\n\x1c\n---\n"), []);
}

// ------------------------------------------------------------------ round trips

/// Whether `page` holds what brain's writing cannot read back as itself: a list item with a comma (an inline list
/// splits on every one), or `tags` of one empty item.
fn lossy(page: &pinax_pages::page::Page) -> bool {
    let commas =
        page.order().iter().any(|k| matches!(page.get(k), Some(Value::List(i)) if i.iter().any(|x| x.contains(','))));
    commas || page.get("tags") == Some(&list(&[""]))
}

/// A key that cannot start a fence or a list item.
fn key() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z][a-z0-9_-]{0,8}",
        prop::sample::select(pinax_pages::fields::names().collect::<Vec<_>>()).prop_map(str::to_owned),
    ]
}

/// One line of text, quotes, colons, brackets and the characters that force quoting included.
fn line() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 \t:#@'\"\\[\\]{}>|*&!%`.,_-]{0,12}"
}

/// A list item: a line with no comma, which an inline list would split.
fn item() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 :#@'\"\\[\\]{}>|*&!%`._-]{0,10}"
}

fn value() -> impl Strategy<Value = Value> {
    prop_oneof![line().prop_map(Value::Text), prop::collection::vec(item(), 0..4).prop_map(Value::List)]
}

/// Frontmatter of distinct keys, each value written as brain would read it back as itself: text in double quotes, a
/// list inline or in a block, its items in double quotes.
fn written() -> impl Strategy<Value = (Vec<(String, Value)>, String, String)> {
    let fields = prop::collection::vec((key(), value(), any::<bool>()), 0..8);
    (fields, "[a-z\n#-]{0,20}").prop_map(|(fields, body)| {
        let mut seen = Vec::new();
        let mut want = Vec::new();
        let mut src = String::from("---\n");
        for (k, v, inline) in fields {
            if seen.contains(&k) {
                continue;
            }
            seen.push(k.clone());
            match &v {
                Value::Text(s) => src.push_str(&format!("{k}: \"{s}\"\n")),
                Value::List(items) if inline || items.is_empty() => {
                    let items: Vec<String> = items.iter().map(|i| format!("\"{i}\"")).collect();
                    src.push_str(&format!("{k}: [{}]\n", items.join(", ")));
                }
                Value::List(items) => {
                    src.push_str(&format!("{k}:\n"));
                    for i in items {
                        src.push_str(&format!("  - \"{i}\"\n"));
                    }
                }
            }
            want.push((k, v));
        }
        src.push_str("---\n");
        src.push_str(&body);
        (want, src, body)
    })
}

proptest! {
    #[test]
    fn written_frontmatter_reads_back_as_written((want, src, body) in written()) {
        let page = parse(&src).expect("frontmatter");
        let got: Vec<(String, Value)> =
            page.order().iter().map(|k| (k.clone(), page.get(k).cloned().expect("a value"))).collect();
        prop_assert_eq!(got, want);
        prop_assert_eq!(page.body(), body.as_str());
        prop_assert!(page.rejects().is_empty());
    }

    #[test]
    fn a_rewrite_reads_back_the_same_and_is_a_fixed_point((_, src, _) in written()) {
        let page = parse(&src).expect("frontmatter");
        prop_assume!(!lossy(&page));
        let once = serialize(&page);
        let again = parse(&once).expect("frontmatter");
        for k in page.order() {
            prop_assert_eq!(again.get(k), page.get(k), "{}", k);
        }
        prop_assert_eq!(serialize(&again), once);
    }

    #[test]
    fn any_text_parses_and_its_rewrite_is_a_fixed_point(src in "---\n[a-z:\\[\\], \"'#\n-]{0,60}") {
        if let Some(page) = parse(&src) {
            let once = serialize(&page);
            let again = serialize(&parse(&once).expect("frontmatter"));
            if !lossy(&page) {
                prop_assert_eq!(again, once);
            }
        }
    }
}
