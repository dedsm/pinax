use serde_json::Value;

#[derive(Clone)]
pub(crate) enum Source {
    Script(String),
    Text,
    Leaves,
    Items(String),
    Menu,
    History,
}

type Made<T> = Box<dyn Fn(Value) -> T>;

pub struct Reading<T> {
    pub(crate) from: Source,
    said: String,
    made: Made<T>,
}

pub trait Reads {
    type Of;

    fn reading(self) -> Reading<Self::Of>;
}

impl<T> Reads for Reading<T> {
    type Of = T;

    fn reading(self) -> Reading<T> {
        self
    }
}

impl Reads for &str {
    type Of = Value;

    fn reading(self) -> Reading<Value> {
        script(self)
    }
}

impl Reads for &String {
    type Of = Value;

    fn reading(self) -> Reading<Value> {
        script(self)
    }
}

impl<T: 'static> Reading<T> {
    fn of(from: Source, said: String, made: impl Fn(Value) -> T + 'static) -> Reading<T> {
        Reading { from, said, made: Box::new(made) }
    }

    #[must_use]
    pub fn called(mut self, said: impl Into<String>) -> Reading<T> {
        self.said = format!("{} ({})", said.into(), self.said);
        self
    }

    #[must_use]
    pub fn map<U: 'static>(self, made: impl Fn(T) -> U + 'static) -> Reading<U> {
        let before = self.made;
        Reading::of(self.from, self.said, move |value| made(before(value)))
    }

    pub(crate) fn said(&self) -> &str {
        &self.said
    }

    pub(crate) fn made(&self, of: Value) -> T {
        (self.made)(of)
    }
}

pub fn script(js: &str) -> Reading<Value> {
    Reading::of(Source::Script(js.to_owned()), js.to_owned(), |value| value)
}

pub(crate) fn read_as<T: serde::de::DeserializeOwned>(value: Value) -> T {
    let said = value.to_string();
    serde_json::from_value(value).unwrap_or_else(|e| panic!("the page was read as {said}: {e}"))
}

pub fn texts(js: &str) -> Reading<Vec<String>> {
    script(js).map(read_as)
}

pub fn text_of(js: &str) -> Reading<String> {
    script(js).map(read_as)
}

pub fn page_text() -> Reading<String> {
    Reading::of(Source::Text, "the text of the page".to_owned(), read_as)
}

pub fn leaves() -> Reading<Vec<String>> {
    Reading::of(Source::Leaves, "the texts of the page".to_owned(), |value| read_as::<Vec<Vec<String>>>(value).concat())
}

pub fn items(list: &str) -> Reading<Vec<Vec<String>>> {
    Reading::of(Source::Items(list.to_owned()), format!("the items of {list:?}"), read_as)
}

pub fn menu() -> Reading<Vec<Vec<String>>> {
    Reading::of(Source::Menu, "the items of the open menu".to_owned(), read_as)
}

pub fn history() -> Reading<Vec<Vec<String>>> {
    Reading::of(Source::History, "the addresses and titles the window went through".to_owned(), read_as)
}

#[derive(Clone, Debug)]
pub(crate) enum Place {
    Field(String),
    Role(String, String),
    At(String),
    Page,
    Where(String),
}

#[derive(Clone, Debug)]
pub struct Part(pub(crate) Place);

pub fn field(label: &str) -> Part {
    Part(Place::Field(label.to_owned()))
}

pub fn named(role: &str, name: &str) -> Part {
    Part(Place::Role(role.to_owned(), name.to_owned()))
}

pub fn at(css: &str) -> Part {
    Part(Place::At(css.to_owned()))
}

pub fn the_page() -> Part {
    Part(Place::Page)
}

pub fn focus_where(js: &str) -> Part {
    Part(Place::Where(js.to_owned()))
}

impl std::fmt::Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            Place::Field(label) => write!(f, "the field {label:?}"),
            Place::Role(role, name) => write!(f, "the {role} {name:?}"),
            Place::At(css) => write!(f, "{css}"),
            Place::Page => write!(f, "the page itself, in no field and no box"),
            Place::Where(js) => write!(f, "what {js} says"),
        }
    }
}

pub fn the_session() -> Part {
    at("[aria-label=\"Agent sessions\"] textarea")
}

pub fn the_box() -> Part {
    at("[role=dialog]")
}

pub fn the_date() -> Part {
    at("[role=dialog] input[type=date]")
}
