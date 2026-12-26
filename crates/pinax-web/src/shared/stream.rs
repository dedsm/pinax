pub struct Line<Given, Said> {
    pub gives: Box<dyn Iterator<Item = Given> + Send>,
    pub takes: Box<dyn FnMut(Said) + Send>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Bytes(Vec<u8>),
    Text(String),
}

pub type Stream = Line<Message, Message>;

pub type Opening = Box<dyn FnOnce() -> Stream + Send>;
