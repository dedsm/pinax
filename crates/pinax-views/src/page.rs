use std::collections::BTreeSet;

use pinax_pages::fields::{FIELDS, is_builtin};
use pinax_pages::page::{Page, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub name: String,
    pub values: Vec<String>,
}

pub fn fields(page: &Page, added: &BTreeSet<String>) -> Vec<Held> {
    let own = FIELDS.iter().filter(|field| field.name != "title" && field.allowed_on(page)).map(|field| field.name);
    let mut named: Vec<&str> = own.collect();
    for key in page.order().iter().filter(|key| added.contains(*key) && !is_builtin(key)) {
        if !named.contains(&key.as_str()) {
            named.push(key);
        }
    }
    named.into_iter().filter_map(|name| Some(Held { name: name.to_owned(), values: said(page.get(name)?)? })).collect()
}

fn said(value: &Value) -> Option<Vec<String>> {
    let values = match value {
        Value::Text(text) => vec![text.clone()],
        Value::List(items) => items.clone(),
    };
    (!value.is_falsy()).then_some(values)
}
