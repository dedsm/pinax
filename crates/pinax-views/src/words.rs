use pinax_kernel::date::Date;

pub(crate) fn counted(days: i64) -> String {
    format!("{days} day{}", if days == 1 { "" } else { "s" })
}

pub(crate) fn capital(said: &str) -> String {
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

pub(crate) fn ago(days: i64) -> String {
    match days {
        ..=0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        days => format!("{} ago", counted(days)),
    }
}

pub(crate) fn dated(date: Date, this_year: Option<i32>) -> String {
    let said = date.worded();
    if this_year == Some(date.year()) { said } else { format!("{said} {}", date.year()) }
}
