use std::path::{Component, Path, PathBuf};

use crate::fixed::KEY_COPY;
use crate::keys::key_path;
use crate::ports::{GitCrypt, NotWritten, RepoProbe};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub at: PathBuf,
    pub stick: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    Whole,
    NotWritten(NotWritten),
    NotTheSame,
}

pub fn copy_the_key(
    repo: &dyn RepoProbe,
    gitcrypt: &dyn GitCrypt,
    store: &Path,
    to: &Path,
    replaces: bool,
) -> Result<(Place, Became), String> {
    let folder = repo.git_dir().ok_or("git cannot say where the repository is")?;
    let key = gitcrypt.read_key(&key_path(&folder))?;
    let at = gitcrypt.copy_at(to, KEY_COPY);
    let written =
        if at.starts_with(store) { Err(NotWritten::InTheStore) } else { gitcrypt.write_copy(&at, &key, replaces) };
    let became = match written {
        Err(why) => Became::NotWritten(why),
        Ok(()) if gitcrypt.read_key(&at).as_ref() == Ok(&key) => Became::Whole,
        Ok(()) => Became::NotTheSame,
    };
    Ok((Place { stick: stick_of(&at), at }, became))
}

fn stick_of(at: &Path) -> Option<String> {
    let folder = at.parent()?;
    let names = |under: &str| -> Option<Vec<String>> {
        let rest = folder.strip_prefix(under).ok()?.components();
        rest.map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
    };
    let of_a_person = ["/run/media", "/media"].into_iter().find_map(names);
    match of_a_person {
        Some(names) => names.into_iter().take(2).next_back(),
        None => names("/Volumes")?.into_iter().next(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_is_known_by_where_each_system_shows_one() {
        let of = |at: &str| stick_of(Path::new(at));
        let blue = || Some("BLUE STICK".to_owned());
        assert_eq!(of("/media/robin/BLUE STICK/pinax.key"), blue());
        assert_eq!(of("/run/media/robin/BLUE STICK/keys/pinax.key"), blue());
        assert_eq!(of("/media/BLUE STICK/pinax.key"), blue());
        assert_eq!(of("/Volumes/BLUE STICK/keys/of/mine/pinax.key"), blue());
        for here in ["/home/robin/pinax.key", "/home/robin/media/x/y/pinax.key", "/media/pinax.key", "/mnt/x/pinax.key"]
        {
            assert_eq!(of(here), None, "{here}");
        }
    }
}
