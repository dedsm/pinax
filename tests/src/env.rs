use crate::Sandbox;

impl Sandbox {
    pub fn without(mut self, key: &str) -> Sandbox {
        self.extra.push((key.into(), None));
        self
    }

    pub fn in_zone(self, tz: &str) -> Sandbox {
        self.with_env("TZ", tz)
    }
}
