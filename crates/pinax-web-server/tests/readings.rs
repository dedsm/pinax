#![cfg_attr(test, allow(clippy::too_many_lines))]

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use pinax_web::shared::answer::{Answer, App, Reply, Request};
use pinax_web::shared::ports::Tell;
use pinax_web_server::server::listen;

const WAIT: Duration = Duration::from_secs(20);

struct Store {
    readings: usize,
    port: u16,
    tell: Tell,
    says: Sender<usize>,
    asked: Vec<TcpStream>,
}

fn sent(port: u16, text: &str) -> TcpStream {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("a connection");
    stream.write_all(text.as_bytes()).expect("sent");
    stream
}

fn asks(port: u16, path: &str) -> TcpStream {
    let stream = sent(port, &format!("GET {path} HTTP/1.1\r\nHost: here\r\n\r\n"));
    is_refused_before_it_is_queued(port);
    stream
}

fn is_refused_before_it_is_queued(port: u16) {
    let mut answered = String::new();
    sent(port, "no request\r\n\r\n").read_to_string(&mut answered).expect("an answer");
    assert!(answered.contains("400"), "{answered}");
}

impl Store {
    fn is_written_three_times(&mut self) {
        for _ in 0..3 {
            (self.tell)();
            self.is_asked("/between");
        }
    }

    fn is_asked(&mut self, path: &str) {
        self.asked.push(asks(self.port, path));
    }
}

impl App for Store {
    fn takes_a_body(&self, _: &Request) -> bool {
        false
    }

    fn answer(&mut self, request: &Request) -> Reply {
        match request.path.as_str() {
            "/told" if self.readings < 3 => return Reply::Held,
            "/saves" => self.is_written_three_times(),
            "/last" => self.says.send(self.readings).expect("heard"),
            _ => {}
        }
        Reply::Answer(Answer::nothing_yet())
    }

    fn changed(&mut self) {
        self.readings += 1;
        match self.readings {
            1 => self.is_written_three_times(),
            2 => {
                (self.tell)();
                self.is_asked("/last");
            }
            _ => {}
        }
    }
}

#[test]
fn ac161c_however_many_files_are_written_while_the_store_is_read_one_more_reading_follows() {
    let listening = listen(None).expect("a port");
    let port = listening.port();
    let mut serving = listening.starts(|| std::process::abort());
    let tell = serving.told_of_changes();
    let (says, readings) = channel();
    std::thread::spawn(move || {
        let mut store = Store { readings: 0, port, tell, says, asked: Vec::new() };
        serving.serve(&mut store);
    });
    let mut waits = asks(port, "/told");
    let _saves = asks(port, "/saves");
    let readings = readings.recv_timeout(WAIT).expect("the request made while the store was read a second time");
    assert_eq!(
        readings, 3,
        "one for the writes during a save, one for those during it, one for the write during that one"
    );
    waits.set_read_timeout(Some(WAIT)).expect("a bound");
    let mut said = [0; 12];
    waits.read_exact(&mut said).expect("whoever waits to be told is answered after the last reading");
    assert_eq!(&said, b"HTTP/1.1 204");
}
