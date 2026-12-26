use std::sync::LazyLock;

use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::manual::templates;
use pinax_meetings::meet::title;
use pinax_meetings::state::Node;
use pinax_pages::new::skeletons;
use pinax_pages::page::{Page, stem};
use pinax_views::page::named;
use pinax_web::shared::body::Templates;
use pinax_web::shared::sheet::Titled;

pub static TEMPLATES: LazyLock<Templates> = LazyLock::new(|| Templates::of(skeletons().chain(templates())));

pub struct Named<'a> {
    pub path: &'a RelPath,
    pub page: Option<&'a Page>,
    pub is_page: bool,
    pub title: &'a str,
    pub body: &'a str,
}

pub fn crumbs(above: &[&Node]) -> Vec<Titled> {
    above.iter().rev().map(|(at, page)| Titled::new(at, named(at, page))).collect()
}

pub fn titled(path: &RelPath, page: Option<&Page>) -> Titled {
    Titled::new(path, page.map_or_else(|| stem(path.as_str()), |page| title(path, page)))
}
