use include_dir::{Dir, include_dir};
use pinax_web::shared::answer::File;

static APP: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../../web/dist");

pub fn file(path: &str) -> Option<File> {
    let kind = mime_guess::from_path(path).first_or_octet_stream().to_string();
    APP.get_file(path).map(|file| File { kind, bytes: file.contents() })
}
