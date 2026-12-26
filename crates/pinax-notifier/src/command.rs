use std::ffi::{OsStr, OsString};

use pinax_attention::ports::Notifier;
use pinax_exec::run::Command;

pub struct Sender {
    program: OsString,
    args: Vec<OsString>,
}

impl Sender {
    pub fn new(program: &OsStr, args: &[OsString]) -> Sender {
        Sender { program: program.to_owned(), args: args.to_vec() }
    }
}

impl Notifier for Sender {
    fn show(&self, message: &str) -> Result<(), String> {
        let ran = Command::new(&self.program).args(&self.args).args([message]).run();
        ran.detail().map_or(Ok(()), |why| Err(why.to_owned()))
    }
}
