use pinax_kernel::date::Date;

pub(crate) fn counted(days: i64) -> String {
    format!("{days} day{}", if days == 1 { "" } else { "s" })
}

pub(crate) fn days_to(days: i64) -> String {
    match days {
        0 => "today".to_owned(),
        d if d > 0 => format!("{} left", counted(d)),
        d => format!("{} late", counted(-d)),
    }
}

pub(crate) fn dated(date: Date, this_year: Option<i32>) -> String {
    let said = date.worded();
    if this_year == Some(date.year()) { said } else { format!("{said} {}", date.year()) }
}
