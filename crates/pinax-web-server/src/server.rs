use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use pinax_web::answer::{Answer, App, HEADERS, Request};
use pinax_web::ports::Tell;
use tokio::net::TcpListener;
use tokio::runtime::{Builder, Runtime};
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::oneshot;
use tokio::time::timeout;

const LARGEST_SCREEN: usize = 64 << 20;

// D-042
const HELD: Duration = Duration::from_secs(60);

type Asked = (Request, oneshot::Sender<Reply>);

enum Reply {
    Now(Answer),
    Later(oneshot::Receiver<Answer>),
}

enum Heard {
    Knocked(Request, oneshot::Sender<bool>),
    Asked(Asked),
    Changed,
}

pub struct Listening {
    runtime: Runtime,
    listener: TcpListener,
    ends: [Signal; 2],
    port: u16,
    tells: Sender<Heard>,
    heard: Receiver<Heard>,
}

pub fn listen(port: Option<u16>) -> io::Result<Listening> {
    let runtime = Builder::new_current_thread().enable_io().enable_time().build()?;
    let (listener, ends) = runtime.block_on(async {
        let ends = [signal(SignalKind::interrupt())?, signal(SignalKind::terminate())?];
        let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port.unwrap_or(0)));
        io::Result::Ok((TcpListener::bind(at).await?, ends))
    })?;
    let port = listener.local_addr()?.port();
    let (tells, heard) = channel();
    Ok(Listening { runtime, listener, ends, port, tells, heard })
}

impl Listening {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn told_of_changes(&self) -> Tell {
        let tells = self.tells.clone();
        Box::new(move || drop(tells.send(Heard::Changed)))
    }

    pub fn serve(self, site: &mut dyn App, interrupted: fn() -> !) -> io::Error {
        let Listening { runtime, listener, ends: [mut interrupt, mut terminate], tells, heard, .. } = self;
        let app = Router::new().fallback(ask).with_state(tells);
        let server = std::thread::spawn(move || {
            runtime.block_on(async {
                tokio::select! {
                    served = axum::serve(listener, app) => served,
                    _ = interrupt.recv() => interrupted(),
                    _ = terminate.recv() => interrupted(),
                }
            })
        });
        let mut held: Vec<(Request, oneshot::Sender<Answer>)> = Vec::new();
        for heard in heard {
            match heard {
                Heard::Asked((request, reply)) if !reply.is_closed() => {
                    let said = site.answer(&request).map_or_else(
                        || {
                            let (later, answered) = oneshot::channel();
                            held.push((request, later));
                            Reply::Later(answered)
                        },
                        Reply::Now,
                    );
                    let _ = reply.send(said);
                }
                Heard::Asked(_) => {}
                Heard::Knocked(head, reply) => drop(reply.send(site.takes_a_body(&head))),
                Heard::Changed => {
                    site.changed();
                    for (request, later) in std::mem::take(&mut held) {
                        match site.answer(&request) {
                            Some(answer) => drop(later.send(answer)),
                            None => held.push((request, later)),
                        }
                    }
                }
            }
            held.retain(|(_, reply)| !reply.is_closed());
        }
        let served = server.join().unwrap_or(Ok(()));
        served.err().unwrap_or_else(|| io::Error::other("the server ended"))
    }
}

async fn ask(State(asks): State<Sender<Heard>>, method: Method, uri: Uri, headers: HeaderMap, body: Body) -> Response {
    let mut request = Request {
        method: method.to_string(),
        path: uri.path().to_owned(),
        query: uri.query().map(str::to_owned),
        host: given(&headers, header::HOST),
        origin: given(&headers, header::ORIGIN),
        authorization: given(&headers, header::AUTHORIZATION),
        body: Vec::new(),
    };
    if method == Method::POST && is_let_in(&asks, &request).await {
        request.body = to_bytes(body, LARGEST_SCREEN).await.unwrap_or_default().into();
    }
    let (reply, answered) = oneshot::channel();
    let _ = asks.send(Heard::Asked((request, reply)));
    let answer = match answered.await {
        Ok(Reply::Now(answer)) => Ok(answer),
        Ok(Reply::Later(answered)) => timeout(HELD, answered).await.unwrap_or_else(|_| Ok(Answer::nothing_yet())),
        Err(ended) => Err(ended),
    };
    let mut response = match answer {
        Ok(Answer { status, kind, body }) => {
            let status = StatusCode::from_u16(status.code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, [(header::CONTENT_TYPE, kind.into_owned())], body.into_owned()).into_response()
        }
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    for (name, value) in HEADERS {
        response.headers_mut().insert(HeaderName::from_static(name), header::HeaderValue::from_static(value));
    }
    response
}

async fn is_let_in(asks: &Sender<Heard>, head: &Request) -> bool {
    let (reply, answered) = oneshot::channel();
    let _ = asks.send(Heard::Knocked(head.clone(), reply));
    answered.await.unwrap_or(false)
}

fn given(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    let values: Vec<_> = headers.get_all(name).iter().map(|v| String::from_utf8_lossy(v.as_bytes())).collect();
    (!values.is_empty()).then(|| values.join(", "))
}
