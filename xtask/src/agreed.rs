use crate::is_day;

const FORM: &str = "`- **Agreed**: <YYYY-MM-DD>, <what was agreed, or its decision record>`, \
                    `follow-up: <what it mends>` or `proposal: <id>` (docs/design/epics/index.md, Format)";

pub fn problem(id: &str, agreed: Option<&str>) -> Option<String> {
    let Some(agreed) = agreed else {
        return Some(format!("story {id} has no Agreed: {FORM}"));
    };
    unread(agreed).map(|why| format!("story {id}'s Agreed {why}: {FORM}"))
}

fn unread(value: &str) -> Option<String> {
    let value = value.trim();
    let end = value.find([',', ':']).unwrap_or(value.len());
    let (opens, said) = (value[..end].trim(), value[end..].trim_matches([',', ':', '.', ' ']));
    match opens {
        "follow-up" => said.is_empty().then(|| "says follow-up and not what it mends".to_owned()),
        "proposal" => (!is_proposal(said)).then(|| format!("names no proposal: {said:?}")),
        day if !is_day(day) => Some(format!("opens with no day: {day:?}")),
        day => said.is_empty().then(|| format!("gives {day} and not what was agreed")),
    }
}

fn is_proposal(id: &str) -> bool {
    id.strip_prefix('P').is_some_and(|number| number.parse::<u32>().is_ok())
}

#[cfg(test)]
mod tests {
    use super::unread;

    #[test]
    fn each_of_the_three_forms_is_read_and_a_part_left_out_is_said() {
        for whole in ["2026-12-28, D-081", "2026-12-28: a check", "follow-up: a count", "proposal: P107."] {
            assert_eq!(unread(whole), None, "{whole}");
        }
        for (part, why) in [
            ("2026-12-28", "gives 2026-12-28 and not what was agreed"),
            ("2026-02-30, D-081", "opens with no day: \"2026-02-30\""),
            ("follow-up:", "says follow-up and not what it mends"),
            ("proposal: 107", "names no proposal: \"107\""),
        ] {
            assert_eq!(unread(part).as_deref(), Some(why), "{part}");
        }
    }
}
