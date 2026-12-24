use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;

#[derive(Clone, Copy, Debug)]
pub struct Moving<'a> {
    pub from: &'a RelPath,
    pub to: &'a RelPath,
    pub page: Option<&'a Page>,
    pub rewritten: &'a [RelPath],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub out: Vec<String>,
    pub err: Vec<String>,
}

pub trait RelocationHook {
    fn refuse(&self, from: &RelPath) -> Option<Refusal> {
        let _ = from;
        None
    }

    fn moving(&self, moving: &Moving<'_>) -> Result<Said, Refusal> {
        let _ = moving;
        Ok(Said::default())
    }
}
