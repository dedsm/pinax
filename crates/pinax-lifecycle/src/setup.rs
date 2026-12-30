use strum::VariantArray;

pub const NOTHING_THERE: &str = "nothing of pinax setup's is there";

#[derive(Clone, Copy, Debug, PartialEq, Eq, VariantArray)]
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
    Agents,
    Reminders,
}

impl Question {
    pub fn all() -> impl Iterator<Item = &'static str> {
        Act::VARIANTS.iter().flat_map(|act| Question::VARIANTS.iter().map(|question| question.asks(*act)))
    }

    pub fn asks(self, act: Act) -> &'static str {
        match (self, act) {
            (Question::Agents, Act::Write) => "Write this?",
            (Question::Agents, Act::Remove) => "Take this away?",
            (Question::Reminders, Act::Write) => "Start the reminders?",
            (Question::Reminders, Act::Remove) => "Take the reminders away?",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Out(String),
    LeftOut(String),
}

pub trait Part {
    fn stands(&self) -> Vec<Said>;

    fn is_kept(&self) -> bool {
        false
    }

    fn is_out_of_reach(&self) -> bool {
        false
    }

    fn proposed(&self) -> Vec<String>;

    fn question(&self) -> Question;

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
