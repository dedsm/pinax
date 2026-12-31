use strum::VariantArray;

pub const NOTHING_THERE: &str = "nothing of pinax setup's is there";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Write,
    Remove,
}

impl Act {
    pub fn refused(self) -> &'static str {
        match self {
            Act::Write => "nothing was written",
            Act::Remove => "nothing was taken away",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray)]
pub enum Question {
    WriteTheAgents,
    StartTheReminders,
    AddTheApp,
    UpdateTheApp,
    TakeTheAgents,
    TakeTheReminders,
    TakeTheApp,
}

impl Question {
    pub fn all() -> impl Iterator<Item = &'static str> {
        Question::VARIANTS.iter().map(|question| question.asks())
    }

    pub fn asks(self) -> &'static str {
        match self {
            Question::WriteTheAgents => "Write this?",
            Question::StartTheReminders => "Start the reminders?",
            Question::AddTheApp => "Add the Pinax app to your menu?",
            Question::UpdateTheApp => "Bring the Pinax app up to date?",
            Question::TakeTheAgents => "Take this away?",
            Question::TakeTheReminders => "Take the reminders away?",
            Question::TakeTheApp => "Take the app away?",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Out(String),
    LeftOut(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Connection {
    Offered,
    Connected,
    ByHomeManager,
    Failed(String),
    Left,
}

pub trait Part {
    fn stands(&self) -> Vec<Said>;

    fn is_kept(&self) -> bool {
        false
    }

    fn is_out_of_reach(&self) -> bool {
        false
    }

    fn is_home_manager_s(&self) -> bool {
        false
    }

    fn proposed(&self) -> Vec<String>;

    fn question(&self) -> Question;

    fn asks(&self) -> String {
        self.question().asks().to_owned()
    }

    fn begins(&self) -> Option<String> {
        None
    }

    fn refused(&self) -> &'static str;

    fn carry_out(&self) -> Vec<Said>;
}

pub fn is_yes(answer: &str) -> bool {
    ["y", "yes"].iter().any(|yes| answer.trim().eq_ignore_ascii_case(yes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_yes_is_a_yes() {
        assert!(["y", "Y", "yes", " Yes\n"].into_iter().all(is_yes));
        assert!(!["", "\n", "n", "no", "yess", "ye", "ok"].into_iter().any(is_yes));
    }
}
