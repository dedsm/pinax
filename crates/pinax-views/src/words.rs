use pinax_kernel::date::Date;

const HALF_A_YEAR: i64 = 183;

pub(crate) fn counted(days: i64) -> String {
    format!("{days} day{}", if days == 1 { "" } else { "s" })
}

pub(crate) fn on_a_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn capital(said: &str) -> String {
    let mut letters = said.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

pub(crate) fn due(on: Date, today: Date) -> String {
    match on.days_since(today) {
        days if days < 0 => days_to(days),
        _ => format!("Due {}", dated(on, Some(today.year()))),
    }
}

pub(crate) fn days_to(days: i64) -> String {
    match days {
        0 => "today".to_owned(),
        d if d > 0 => format!("{} left", counted(d)),
        d => format!("{} late", counted(-d)),
    }
}

pub(crate) fn away(days: i64) -> String {
    if days > 0 { format!("in {}", counted(days)) } else { days_to(days) }
}

pub(crate) fn near(date: Date, today: Date) -> String {
    dated(date, (date.days_since(today).abs() <= HALF_A_YEAR).then(|| date.year()))
}

pub fn listed_in_words(names: &[String]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

pub(crate) fn ago(days: i64) -> String {
    match days {
        ..=0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        days => format!("{} ago", counted(days)),
    }
}

pub fn day(on: Date, today: Date) -> String {
    match today.days_since(on) {
        0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        _ => dated(on, Some(today.year())),
    }
}

pub(crate) fn month(date: Date) -> String {
    date.worded().split_once(' ').map(|(_, month)| month.to_owned()).unwrap_or_default()
}

pub(crate) fn dated(date: Date, this_year: Option<i32>) -> String {
    let said = date.worded();
    if this_year == Some(date.year()) { said } else { format!("{said} {}", date.year()) }
}
