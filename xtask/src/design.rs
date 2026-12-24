use jiff::civil::Date;
use serde::Serialize;

use crate::Source;

const PICTURES: &str = "docs/design/web-app";

pub const DRAWN: [&str; 2] = ["web", "webapp"];

#[derive(Serialize, Clone, Debug, Default)]
pub struct Design {
    pictures: Vec<String>,
    approved: Option<String>,
    none: Option<String>,
    #[serde(skip)]
    unread: Vec<String>,
}

impl Design {
    pub fn of(value: &str) -> Design {
        let value = value.replace('`', "");
        let value = value.trim().trim_end_matches('.').trim();
        if let Some(reason) = value.strip_prefix("none").filter(|rest| rest.is_empty() || rest.starts_with(':')) {
            let reason = reason.trim_start_matches(':').trim();
            let unread = if reason.is_empty() { vec!["says none with no reason".to_owned()] } else { Vec::new() };
            return Design { none: Some(reason.to_owned()), unread, ..Design::default() };
        }
        let mut design = Design::default();
        for part in value.split(',').map(str::trim).filter(|part| !part.is_empty()) {
            match part.strip_prefix("approved") {
                Some(day) if day.is_empty() || day.starts_with(' ') => design.approve(day.trim()),
                _ if part.ends_with(".png") && !part.contains('/') => {
                    design.pictures.push(format!("{PICTURES}/{part}"));
                }
                _ => design.unread.push(format!("names {part:?}, which is no picture's file name in {PICTURES}")),
            }
        }
        if design.pictures.is_empty() && design.unread.is_empty() {
            design.unread.push("names no picture".to_owned());
        }
        if design.approved.is_none() && design.unread.is_empty() {
            design.unread.push("says no day it was approved".to_owned());
        }
        design
    }

    fn approve(&mut self, day: &str) {
        match day.parse::<Date>() {
            Ok(date) if date.to_string() == day => self.approved = Some(day.to_owned()),
            _ => self.unread.push(format!("is approved on no day: approved {day:?}")),
        }
    }
}

pub fn problems(
    id: &str,
    design: Option<&Design>,
    contexts: &[String],
    drawn: &[String],
    source: &Source,
) -> Vec<String> {
    const FORM: &str = "`- **Design**: <picture>, <picture>, approved <YYYY-MM-DD>`, or `none: <reason>` \
                        (docs/design/epics/index.md, Format)";
    let Some(design) = design else {
        let named = contexts.iter().find(|name| drawn.contains(name));
        return named
            .map(|name| format!("story {id} names the context {name} and has no Design: {FORM}"))
            .into_iter()
            .collect();
    };
    let unread = design.unread.iter().map(|why| format!("story {id}'s Design {why}: {FORM}"));
    let missing = design.pictures.iter().filter(|picture| !source.holds(picture));
    unread.chain(missing.map(|picture| format!("story {id}'s Design names {picture}, which is not there"))).collect()
}
