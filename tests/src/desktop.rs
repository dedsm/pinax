use std::collections::HashMap;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};

use zbus::{Connection, OwnedVariant, connection};

use crate::{Sandbox, SetUp};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notified {
    pub app: String,
    pub title: String,
    pub text: String,
}

type Sent = Arc<Mutex<Vec<Notified>>>;

pub struct Desktop {
    sent: Sent,
}

struct Bus;

#[zbus::interface(name = "org.freedesktop.DBus")]
impl Bus {
    fn hello(&self) -> String {
        ":1.1".to_owned()
    }

    fn add_match(&self, _rule: String) {}

    fn remove_match(&self, _rule: String) {}

    fn get_name_owner(&self, name: String) -> String {
        name
    }
}

struct Notifications(Sent);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    #[expect(clippy::too_many_arguments)]
    fn notify(
        &self,
        app: String,
        _replaces: u32,
        _icon: String,
        title: String,
        text: String,
        _actions: Vec<String>,
        _hints: HashMap<String, OwnedVariant>,
        _timeout: i32,
    ) -> u32 {
        self.0.lock().expect("what was shown").push(Notified { app, title, text });
        1
    }
}

fn served(stream: UnixStream, sent: Sent) -> zbus::Result<Connection> {
    let served = connection::Builder::unix_stream(stream)
        .server(zbus::Guid::generate())
        .p2p()
        .serve_at("/org/freedesktop/DBus", Bus)
        .serve_at("/org/freedesktop/Notifications", Notifications(sent));
    zbus::block_on(served.build())
}

impl Sandbox {
    #[track_caller]
    pub fn with_a_desktop(self) -> (Sandbox, Desktop) {
        let at = self.real().join("desktop");
        let listener = UnixListener::bind(&at).set_up("the desktop's bus");
        let sent = Sent::default();
        let shown = sent.clone();
        std::thread::spawn(move || {
            let mut open = Vec::new();
            for stream in listener.incoming() {
                let stream = stream.set_up("a caller of the bus");
                open.push(served(stream, shown.clone()).set_up("the desktop's bus"));
            }
        });
        let address = format!("unix:path={}", at.display());
        (self.with_env("DBUS_SESSION_BUS_ADDRESS", &address), Desktop { sent })
    }
}

impl Desktop {
    pub fn shown(&self) -> Vec<Notified> {
        self.sent.lock().expect("what was shown").clone()
    }
}
