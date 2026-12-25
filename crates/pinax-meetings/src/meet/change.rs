use pinax_kernel::date::Date;
use pinax_kernel::refusal::Refusal;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;

use super::{UPDATED, a_topic, add_topic, bad, split, with_body, written_on};
use crate::topics::{Topic, collapsed, decided_range, mark_of, topics_of};

pub const BECAUSE: &str = " — ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Topic { topic: String, on: Date, today: Date },
    Tick { topic: String, to: bool },
    Decision(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMade {
    Refused(Refusal),
    NoSuchTopic,
}

impl From<Refusal> for NotMade {
    fn from(refusal: Refusal) -> NotMade {
        NotMade::Refused(refusal)
    }
}

fn over(text: &str, page: &Page, body: &str) -> String {
    format!("{}{body}", &text[..text.len() - page.body().len()])
}

fn without(body: &str, at: usize) -> String {
    let mut lines: Vec<&str> = body.split('\n').collect();
    lines.remove(at);
    lines.join("\n")
}

fn named(body: &str, topic: &str) -> Vec<Topic> {
    topics_of(body, "").into_iter().filter(|held| held.text == topic && !held.struck).collect()
}

fn marked(body: &str, line: usize, mark: &str) -> Option<String> {
    let mut lines: Vec<String> = body.split('\n').map(str::to_owned).collect();
    let held = lines.get_mut(line)?;
    let at = mark_of(held)?;
    held.replace_range(at..=at, mark);
    Some(lines.join("\n"))
}

fn mark_at(body: &str, line: usize) -> Option<String> {
    let line = body.split('\n').nth(line)?;
    Some(line[mark_of(line)?..].chars().next()?.to_string())
}

fn with_decision(body: &str, line: &str) -> String {
    let (mut lines, clean) = split(body);
    let Some((from, end)) = decided_range(&clean) else {
        let gap = if body.is_empty() || body.ends_with('\n') { "" } else { "\n" };
        return format!("{body}{gap}\n## Decisions\n{line}\n");
    };
    let last = (from..end).rev().find(|&n| !lines[n].trim().is_empty()).unwrap_or(from);
    lines.insert(last + 1, line.to_owned());
    lines.join("\n")
}

impl Edit {
    pub fn topic(given: &str, on: Date, today: Date) -> Result<Edit, Refusal> {
        Ok(Edit::Topic { topic: a_topic(given)?, on, today })
    }

    pub fn decision(what: &str, why: &str) -> Result<Edit, Refusal> {
        let (what, why) = (collapsed(what), collapsed(why));
        let line = if why.is_empty() { format!("- {what}") } else { format!("- {what}{BECAUSE}{why}") };
        if line.contains("<!--") || line.contains("-->") {
            return Err(bad("a decision cannot contain an HTML comment marker"));
        }
        Ok(Edit::Decision(line))
    }

    pub fn on(&self, text: &str) -> Result<Option<String>, NotMade> {
        let page = parse(text).ok_or_else(|| bad("the page has no frontmatter"))?;
        let body = page.body();
        match self {
            Edit::Topic { topic, on, today } => {
                Ok(Some(written_on(&page, &add_topic(body, &on.to_string(), topic)?, *today)))
            }
            Edit::Tick { topic, to } => {
                let held = named(body, topic);
                let Some(open) = held.iter().find(|held| held.ticked != *to) else {
                    return if held.is_empty() { Err(NotMade::NoSuchTopic) } else { Ok(None) };
                };
                Ok(marked(body, open.line, if *to { "x" } else { " " }).map(|body| over(text, &page, &body)))
            }
            Edit::Decision(line) => Ok(Some(over(text, &page, &with_decision(body, line)))),
        }
    }

    pub fn back(&self, was: Option<&str>, now: &str, text: &str) -> Option<String> {
        if let Some(was) = was.filter(|_| text == now) {
            return Some(was.to_owned());
        }
        let page = parse(text)?;
        let body = page.body();
        match self {
            Edit::Topic { topic, .. } => {
                let written = format!("- [ ] {topic}");
                let mut held = named(body, topic).into_iter();
                let line = held.find(|held| body.split('\n').nth(held.line) == Some(&written))?.line;
                let body = without(body, line);
                let stamped = |text: &str| parse(text)?.get(UPDATED).cloned();
                match was.and_then(stamped).filter(|was| page.get(UPDATED) != Some(was)) {
                    Some(before) if stamped(now).as_ref() == page.get(UPDATED) => {
                        let mut page = page;
                        page.set(UPDATED, before);
                        Some(with_body(&page, &body))
                    }
                    _ => Some(over(text, &page, &body)),
                }
            }
            Edit::Tick { topic, to } => {
                let before = parse(was?)?;
                let of_that_name = named(before.body(), topic);
                let nth = of_that_name.iter().position(|held| held.ticked != *to)?;
                let mark = mark_at(before.body(), of_that_name[nth].line)?;
                let line = named(body, topic).get(nth).filter(|held| held.ticked == *to)?.line;
                marked(body, line, &mark).map(|body| over(text, &page, &body))
            }
            Edit::Decision(line) => {
                let (lines, clean) = split(body);
                let (from, end) = decided_range(&clean)?;
                let at = (from + 1..end).rev().find(|&n| lines[n] == *line)?;
                Some(over(text, &page, &without(body, at)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "---\ntitle: T\nupdated: 2026-12-01\n---\n\n## Topics\n- [ ] The rota\n  * [X] The rota\n\n## Notes\n\n- [ ] The bell\n";

    fn day(day: &str) -> Date {
        day.parse().expect("a date")
    }

    fn topic(words: &str) -> Edit {
        Edit::topic(words, day("2026-12-09"), day("2026-12-09")).expect("a topic")
    }

    fn tick(topic: &str, to: bool) -> Edit {
        Edit::Tick { topic: topic.to_owned(), to }
    }

    fn made(edit: &Edit, text: &str) -> String {
        edit.on(text).expect("no refusal").expect("a change")
    }

    #[test]
    fn a_tick_changes_the_mark_of_the_first_topic_of_that_name_that_stands_otherwise() {
        assert_eq!(made(&tick("The rota", true), PAGE), PAGE.replacen("[ ] The rota", "[x] The rota", 1));
        let open = tick("The rota", false);
        let now = made(&open, PAGE);
        assert_eq!(now, PAGE.replace("[X]", "[ ]"));
        assert_eq!(open.back(Some(PAGE), &now, &format!("{now}More.\n")), Some(format!("{PAGE}More.\n")));
    }

    #[test]
    fn a_tick_finds_a_topic_among_the_topics_alone_and_one_that_stands_so_already_changes_nothing() {
        assert_eq!(tick("The bell", true).on(PAGE), Err(NotMade::NoSuchTopic));
        assert_eq!(tick("The rota", true).on(&PAGE.replace("- [ ]", "- [x]")), Ok(None));
        assert_eq!(tick("The rota", true).on(&PAGE.replace("The rota", "~~The rota~~")), Err(NotMade::NoSuchTopic));
    }

    #[test]
    fn a_topic_taken_back_leaves_what_was_written_since_and_the_day_it_was_updated_as_that_left_it() {
        let ferry = topic("The ferry");
        let now = made(&ferry, PAGE);
        assert_eq!(ferry.back(Some(PAGE), &now, &now), Some(PAGE.to_owned()));
        assert_eq!(ferry.back(Some(PAGE), &now, &format!("{now}More.\n")), Some(format!("{PAGE}More.\n")));
        let later = now.replace("updated: 2026-12-09", "updated: 2026-12-10");
        assert_eq!(ferry.back(Some(PAGE), &now, &later), Some(PAGE.replace("2026-12-01", "2026-12-10")));
        for since in ["- [x] The ferry", "- [ ] ~~The ferry~~", "- [ ] The ferries"] {
            assert_eq!(ferry.back(Some(PAGE), &now, &now.replace("- [ ] The ferry", since)), None, "{since}");
        }
    }

    #[test]
    fn a_decision_goes_last_in_its_section_or_makes_one_and_is_taken_back_alone() {
        let decision = Edit::decision(" Go  by sea ", "It is\nquick").expect("a decision");
        let line = "- Go by sea — It is quick\n";
        let now = made(&decision, PAGE);
        assert_eq!(now, format!("{PAGE}\n## Decisions\n{line}"));
        let page = format!("{PAGE}\n## Decisions\n- Pat leads\n\n## Odds\n");
        let want = page.replace("- Pat leads\n", &format!("- Pat leads\n{line}"));
        assert_eq!(made(&decision, &page), want);
        assert_eq!(decision.back(Some(&page), &want, &format!("{want}More.\n")), Some(format!("{page}More.\n")));
        assert_eq!(decision.back(Some(&page), &want, &want.replace("quick", "slow")), None);
        assert_eq!(Edit::decision("Go", " ").expect("a decision"), Edit::Decision("- Go".to_owned()));
        for (what, why) in [("<!-- a", ""), ("a", "b -->")] {
            let refusal = Edit::decision(what, why).expect_err("a refusal");
            assert_eq!(refusal.message(), "a decision cannot contain an HTML comment marker");
        }
    }
}
