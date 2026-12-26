use notify_rust::Notification;
use pinax_attention::ports::Notifier;

const NAME: &str = "pinax";

pub struct Desktop;

impl Notifier for Desktop {
    fn show(&self, message: &str) -> Result<(), String> {
        let shown = Notification::new().appname(NAME).summary(NAME).body(message).show();
        shown.map(drop).map_err(|why| format!("the desktop shows no notification ({why})"))
    }
}
