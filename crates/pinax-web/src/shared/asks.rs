use serde::de::DeserializeOwned;

use crate::shared::answer::{Reply, Request, Status};
use crate::shared::curtain::{Before, Sight};
use crate::shared::run::Run;

pub(crate) struct Asked<'r> {
    pub request: &'r Request,
    pub sight: Sight<'r>,
    pub is_alone: bool,
}

impl Asked<'_> {
    pub(crate) fn body<T: DeserializeOwned>(&self) -> Result<T, Status> {
        serde_json::from_slice(&self.request.body).map_err(|_| Status::Unreadable)
    }
}

type Answers<'o, 'a> = Box<dyn FnOnce(&mut Run<'a>, &Asked<'_>) -> Result<Reply, Status> + 'o>;

pub(crate) type Streams<'o> = Box<dyn FnOnce(Before) -> Result<Reply, Status> + 'o>;

pub(crate) struct Offer<'o, 'a> {
    methods: &'static [&'static str],
    pub takes_a_body: bool,
    pub needs_the_token: bool,
    pub is_private: bool,
    pub answers: Answers<'o, 'a>,
}

impl<'o, 'a> Offer<'o, 'a> {
    fn by(
        methods: &'static [&'static str],
        takes_a_body: bool,
        answers: impl FnOnce(&mut Run<'a>, &Asked<'_>) -> Result<Reply, Status> + 'o,
    ) -> Offer<'o, 'a> {
        Offer { methods, takes_a_body, needs_the_token: true, is_private: false, answers: Box::new(answers) }
    }

    pub(crate) fn reads(answers: impl FnOnce(&mut Run<'a>, &Asked<'_>) -> Result<Reply, Status> + 'o) -> Offer<'o, 'a> {
        Offer::by(&["GET"], false, answers)
    }

    pub(crate) fn follows(
        answers: impl FnOnce(&mut Run<'a>, &Asked<'_>) -> Result<Reply, Status> + 'o,
    ) -> Offer<'o, 'a> {
        Offer::by(&["GET", "POST"], true, answers)
    }

    pub(crate) fn takes(answers: impl FnOnce(&mut Run<'a>, &Asked<'_>) -> Result<Reply, Status> + 'o) -> Offer<'o, 'a> {
        Offer::by(&["POST"], true, answers)
    }

    pub(crate) fn with_no_body(self) -> Offer<'o, 'a> {
        Offer { takes_a_body: false, ..self }
    }

    pub(crate) fn with_no_token(self) -> Offer<'o, 'a> {
        Offer { needs_the_token: false, ..self }
    }

    // D-076
    pub(crate) fn private(self) -> Offer<'o, 'a> {
        Offer { is_private: true, ..self }
    }

    pub(crate) fn is_asked_by(&self, method: &str) -> bool {
        self.methods.contains(&method)
    }
}
