use std::panic::AssertUnwindSafe;
use std::time::Duration;

use pinax_spec::waiting::{Part, at, field, focus_where, items, named, page_text, the_page};
use pinax_spec::{Client, Sandbox};
use serde_json::{Value, json};

const COMES_LATE: &str = "data:text/html,<!doctype html><title>Before</title>
    <label>First <input id=first></label><label>Late <input id=late></label><button>Save</button>
    <ul aria-label=Crew><li>Pat</li></ul><p id=said>Nothing yet</p><script>
    globalThis.pressed = [];
    document.addEventListener('keydown', (at) => pressed.push([at.target.id || at.target.localName, at.key]));
    first.focus();
    globalThis.goesOn = () => setTimeout(() => {
        document.title = 'After';
        said.textContent = 'All is saved';
        document.querySelector('ul').insertAdjacentHTML('beforeend', '<li>Sam</li>');
        late.value = 'typed';
        late.focus();
    }, 300);
</script>";

fn opened(s: &Sandbox) -> Client {
    let mut client = s.client();
    client.open(COMES_LATE);
    client.has_the_focus(&field("First"));
    client
}

#[test]
fn ac200a_a_check_looks_again_until_what_comes_late_is_there() {
    let s = Sandbox::new();
    type Check = fn(&mut Client);
    let checks: [(&str, Check); 8] = [
        ("a script's value", |client| client.has("said.textContent", "All is saved")),
        ("a list", |client| client.has(items("Crew"), [["Pat"], ["Sam"]])),
        ("the value it waited for", |client| {
            let found = client.waits_for("pressed.length + document.querySelectorAll('li').length", "two", |n| *n == 2);
            assert_eq!(found, 2);
        }),
        ("the title", |client| client.is_titled("After")),
        ("a value", |client| client.has_value(&field("Late"), "typed")),
        ("a count", |client| client.has_so_many(&at("li"), 2)),
        ("a text", |client| client.says(&at("#said"), "All is saved")),
        ("the focus", |client| client.is_focused(&field("Late"))),
    ];
    for (what, check) in checks {
        println!("{what}");
        let mut client = opened(&s);
        client.does("void goesOn()");
        check(&mut client);
    }
}

#[test]
fn ac200b_a_key_and_a_typed_text_are_sent_once_the_part_they_name_has_the_focus() {
    let s = Sandbox::new();
    let mut client = opened(&s);
    client.does("void goesOn()");
    client.type_on(&field("Late"), "x");
    client.press_on(&field("Late"), "Home");
    client.has("pressed", json!([["late", "x"], ["late", "Home"]]));
    client.focuses(&named("button", "Save"));
    client.press_on(&focus_where("document.activeElement.textContent === 'Save'"), "a");
    client.press_on(&the_page(), "b");
    client.has("pressed.slice(2)", json!([["button", "a"], ["button", "b"]]));
}

#[test]
fn ac200d_a_fault_that_puts_itself_right_is_told_by_the_one_look_after_its_sign_and_hidden_by_a_wait() {
    let s = Sandbox::new();
    let mut client = s.client();
    client.open("data:text/html,<!doctype html><p id=said>Nothing yet</p><p id=moved>no</p>");
    client.has_by_then("Nothing yet", "moved.textContent", "no");
    client.does("(() => { said.textContent = 'Saved'; moved.textContent = 'yes' })()");
    let said = fails(|| client.has_by_then("Saved", "moved.textContent", "no"));
    assert!(["\"yes\"", "\"no\"", "Saved"].iter().all(|part| said.contains(part)), "{said}");
    client.does("void setTimeout(() => { moved.textContent = 'no' }, 300)");
    client.has("moved.textContent", "no");
}

fn fails(asked: impl FnOnce()) -> String {
    let failed = std::panic::catch_unwind(AssertUnwindSafe(asked)).expect_err("it holds");
    failed.downcast_ref::<String>().expect("what it says").clone()
}

#[test]
fn ac200a_a_check_that_never_holds_says_what_was_wanted_and_what_the_page_had_last() {
    let s = Sandbox::new();
    let mut client = opened(&s);
    client.does("goesOn()");
    client.is_titled("After");
    client.gives_up_after(Duration::from_millis(200));
    let says = |said: &str, words: &[&str]| {
        for word in words {
            assert!(said.contains(word), "expected {word:?} in:\n{said}");
        }
    };
    let said = fails(|| client.has("said.textContent", "All is lost"));
    says(&said, &["said.textContent", "\"All is lost\"", "had last String(\"All is saved\")"]);
    let said = fails(|| client.has(items("Crew"), [["Pat"]]));
    says(&said, &["the items of \"Crew\"", "[[\"Pat\"]]", "had last [[\"Pat\"], [\"Sam\"]]"]);
    let said = fails(|| drop(client.waits_for(page_text(), "with a boat", |text| text.contains("boat"))));
    says(&said, &["the text of the page", "with a boat", "All is saved"]);
    let said = fails(|| drop(client.waits_for("nobody.name", "a name", Value::is_string)));
    says(&said, &["nobody.name", "a name", "nobody is not defined"]);
    says(&fails(|| client.is_titled("Before")), &["the title", "Before", "After"]);
    says(&fails(|| client.has_value(&field("Late"), "said")), &["the field \"Late\"", "said", "typed"]);
    says(&fails(|| client.has_so_many(&at("li"), 3)), &["the count of li", "3", "2"]);
    says(
        &fails(|| client.press_on(&field("First"), "x")),
        &["the field \"First\"", "it was last on", "id=\\\"late\\\""],
    );
    let elsewhere: [Part; 2] = [the_page(), named("button", "Save")];
    for part in elsewhere {
        says(&fails(|| client.type_on(&part, "x")), &["expected the focus in", "it was last on"]);
    }
    client.has("pressed", json!([]));
}
