//! The limit groups (brain.py 8360–8381 `_limit_groups`, 8003 `LIMIT_GROUPS`): how many pages each group's
//! selectors count, against its maximum. A page counts in every group that selects it; a maximum of 0 is no limit.

use pinax_config::resolved::Resolved;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;
use strum::{IntoStaticStr, VariantArray};

/// A limit group, in the order the day lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum GroupKey {
    Focus,
    Active,
    Tracking,
}

impl GroupKey {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

/// A group: its key, its maximum (0: none) and the paths of the pages it counts, sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub key: GroupKey,
    pub max: usize,
    pub items: Vec<RelPath>,
}

impl Group {
    /// Whether it has a maximum and counts more than it.
    pub fn over(&self) -> bool {
        self.max > 0 && self.items.len() > self.max
    }
}

/// What the selectors read of a page: its kind, status, attention and owner, as written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selected<'a> {
    pub kind: Option<&'a str>,
    pub status: Option<&'a str>,
    pub attention: Option<&'a str>,
    pub owner: Option<&'a str>,
}

impl<'a> Selected<'a> {
    /// What the selectors read of `page`.
    pub fn of(page: &'a Page) -> Selected<'a> {
        Selected {
            kind: page.text("kind"),
            status: page.text("status"),
            attention: page.text("attention"),
            owner: page.text("owner"),
        }
    }
}

/// Each group's pages among `pages` (the store's pages with frontmatter, as the selectors read them), by `config`'s
/// `limits.<group>.*`.
pub fn groups(pages: &[(RelPath, Selected<'_>)], config: &Resolved) -> Vec<Group> {
    GroupKey::VARIANTS
        .iter()
        .map(|&key| {
            let at = |part: &str| format!("limits.{}.{part}", key.name());
            let list = |part: &str| config.value(&at(part)).as_list().unwrap_or_default();
            let (kinds, statuses, attentions) = (list("kinds"), list("statuses"), list("attentions"));
            let owner = config.value(&at("owner")).as_str().unwrap_or("any");
            let selects = |page: &Selected<'_>| {
                let named = |names: &[String], value: Option<&str>| value.is_some_and(|v| names.iter().any(|n| n == v));
                // An empty attention is no attention, `none`; an empty owner is `me`.
                let attention = page.attention.filter(|a| !a.is_empty()).unwrap_or("none");
                let mine = page.owner.filter(|o| !o.is_empty()).unwrap_or("me") == "me";
                named(kinds, page.kind)
                    && named(statuses, page.status)
                    && attentions.iter().any(|a| a == attention)
                    && !((owner == "me" && !mine) || (owner == "other" && mine))
            };
            let mut items: Vec<RelPath> =
                pages.iter().filter(|(_, p)| selects(p)).map(|(path, _)| path.clone()).collect();
            items.sort();
            let max = config.value(&at("max")).as_int().and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
            Group { key, max, items }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page<'a>(
        path: &str,
        kind: &'a str,
        status: &'a str,
        attention: Option<&'a str>,
        owner: Option<&'a str>,
    ) -> (RelPath, Selected<'a>) {
        (RelPath::new(path).expect("a path"), Selected { kind: Some(kind), status: Some(status), attention, owner })
    }

    fn pages() -> Vec<(RelPath, Selected<'static>)> {
        vec![
            page("projects/f1.md", "project", "active", Some("focus"), None),
            page("projects/w1.md", "project", "active", None, None),
            page("projects/o1.md", "project", "active", None, Some("sam-roe")),
            page("projects/t1.md", "project", "active", Some("tracking"), None),
            page("projects/b1.md", "project", "blocked", None, None),
            page("projects/i1.md", "project", "idea", Some(""), Some("")),
            page("goals/g1.md", "goal", "active", Some("focus"), None),
        ]
    }

    fn items(groups: &[Group], key: GroupKey) -> Vec<&str> {
        groups.iter().find(|g| g.key == key).expect("a group").items.iter().map(RelPath::as_str).collect()
    }

    #[test]
    fn the_defaults_select_what_the_design_says_and_set_no_maximum() {
        let groups = groups(&pages(), &Resolved::defaults());
        assert_eq!(items(&groups, GroupKey::Focus), ["goals/g1.md", "projects/f1.md"]);
        assert_eq!(items(&groups, GroupKey::Active), ["projects/f1.md", "projects/o1.md", "projects/w1.md"]);
        assert_eq!(items(&groups, GroupKey::Tracking), ["projects/t1.md"]);
        assert!(groups.iter().all(|g| g.max == 0 && !g.over()));
    }

    #[test]
    fn a_group_over_its_maximum_is_over_and_one_at_it_is_not() {
        let group = |n: usize, max: usize| Group {
            key: GroupKey::Active,
            max,
            items: (0..n).map(|i| RelPath::new(&format!("projects/p{i}.md")).expect("a path")).collect(),
        };
        assert!(!group(4, 4).over());
        assert!(group(4, 3).over());
        assert!(!group(9, 0).over());
    }
}
