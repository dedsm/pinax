use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{self, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, HeaderName, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use pinax_web::shared::answer::{Answer, App, Reply, Request, headers as headers_of};
use pinax_web::shared::door::STREAM;
use pinax_web::shared::ports::Tell;
use pinax_web::shared::stream::{Line, Message, Opening};
use tokio::net::TcpListener;
use tokio::runtime::{Builder, Runtime};
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

const LARGEST_SCREEN: usize = 64 << 20;

// D-042
const HELD: Duration = Duration::from_secs(60);

type Asked = (Request, oneshot::Sender<Said>);

enum Said {
    Now(Reply),
    Later(oneshot::Receiver<Reply>),
}

enum Heard {
    Knocked(Request, oneshot::Sender<bool>),
    Asked(Asked),
    Changed,
    Rang,
}

pub struct Listening {
    runtime: Runtime,
    listener: TcpListener,
    ends: [Signal; 2],
    port: u16,
    tells: Sender<Heard>,
    heard: Receiver<Heard>,
    is_told: Arc<AtomicBool>,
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
    Ok(Listening { runtime, listener, ends, port, tells, heard, is_told: Arc::default() })
}

impl Listening {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn starts(self, interrupted: fn() -> !) -> Serving {
        let Listening { runtime, listener, ends: [mut interrupt, mut terminate], tells, heard, is_told, .. } = self;
        let app = Router::new().fallback(ask).with_state(tells.clone());
        let (ends, ended) = oneshot::channel::<()>();
        let (says, over) = channel();
        let server = std::thread::spawn(move || {
            let served = runtime.block_on(async {
                tokio::select! {
                    served = axum::serve(listener, app).with_graceful_shutdown(async { drop(ended.await) }) => served,
                    _ = interrupt.recv() => interrupted(),
                    _ = terminate.recv() => interrupted(),
                }
            });
            let _ = says.send(());
            served
        });
        Serving { server, tells, heard, is_told, held: Vec::new(), ends, over }
    }
}

pub struct Serving {
    server: JoinHandle<io::Result<()>>,
    tells: Sender<Heard>,
    heard: Receiver<Heard>,
    is_told: Arc<AtomicBool>,
    held: Vec<(Request, oneshot::Sender<Reply>)>,
    ends: oneshot::Sender<()>,
    over: Receiver<()>,
}

impl Serving {
    pub fn told_of_changes(&self) -> Tell {
        let (tells, is_told) = (self.tells.clone(), Arc::clone(&self.is_told));
        Box::new(move || {
            if !is_told.swap(true, Ordering::AcqRel) {
                let _ = tells.send(Heard::Changed);
            }
        })
    }

    pub fn told_of_the_hour(&self) -> Tell {
        let tells = self.tells.clone();
        Box::new(move || drop(tells.send(Heard::Rang)))
    }

    pub fn serve(&mut self, site: &mut dyn App) {
        self.asks_again(site);
        while !site.is_over()
            && let Ok(heard) = self.heard.recv()
        {
            match heard {
                Heard::Asked((request, reply)) if !reply.is_closed() => {
                    let said = match site.answer(&request) {
                        Reply::Held => {
                            let (later, answered) = oneshot::channel();
                            self.held.push((request, later));
                            Said::Later(answered)
                        }
                        now => Said::Now(now),
                    };
                    let _ = reply.send(said);
                }
                Heard::Asked(_) => {}
                Heard::Knocked(head, reply) => drop(reply.send(site.takes_a_body(&head))),
                Heard::Rang => site.rang(),
                Heard::Changed => {
                    self.is_told.store(false, Ordering::Release);
                    site.changed();
                    self.asks_again(site);
                }
            }
            self.held.retain(|(_, reply)| !reply.is_closed());
        }
    }

    fn asks_again(&mut self, site: &mut dyn App) {
        for (request, later) in std::mem::take(&mut self.held) {
            match site.answer(&request) {
                Reply::Held => self.held.push((request, later)),
                now => drop(later.send(now)),
            }
        }
    }

    // D-108
    pub fn finishes_within(self, limit: Duration) {
        let Serving { heard, held, ends, over, .. } = self;
        drop((heard, held));
        let _ = ends.send(());
        let _ = over.recv_timeout(limit);
    }

    pub fn ended(self) -> io::Error {
        let served = self.server.join().unwrap_or(Ok(()));
        served.err().unwrap_or_else(|| io::Error::other("the server ended"))
    }
}

async fn ask(
    State(asks): State<Sender<Heard>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    body: Body,
) -> Response {
    let mut request = Request {
        method: method.to_string(),
        path: uri.path().to_owned(),
        query: uri.query().map(str::to_owned),
        host: given(&headers, header::HOST),
        origin: given(&headers, header::ORIGIN),
        fetched_from: given(&headers, HeaderName::from_static("sec-fetch-site")),
        authorization: given(&headers, header::AUTHORIZATION),
        opens: upgrade.is_ok().then(|| given(&headers, header::SEC_WEBSOCKET_PROTOCOL).unwrap_or_default()),
        body: Vec::new(),
    };
    if method == Method::POST && is_let_in(&asks, &request).await {
        request.body = to_bytes(body, LARGEST_SCREEN).await.unwrap_or_default().into();
    }
    let (reply, answered) = oneshot::channel();
    let _ = asks.send(Heard::Asked((request, reply)));
    let mut reply = match answered.await {
        Ok(Said::Now(reply)) => Some(reply),
        Ok(Said::Later(answered)) => {
            timeout(HELD, answered).await.map_or_else(|_| Some(Reply::Answer(Answer::nothing_yet())), Result::ok)
        }
        Err(_) => None,
    };
    while let Some(Reply::Later(later)) = reply {
        reply = tokio::task::spawn_blocking(later).await.ok();
    }
    let given = headers_of(reply.as_ref());
    let mut response = match reply {
        Some(Reply::Answer(Answer { status, kind, body, .. })) => {
            let status = StatusCode::from_u16(status.code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, [(header::CONTENT_TYPE, kind.into_owned())], body.into_owned()).into_response()
        }
        Some(Reply::Stream(open)) => match upgrade {
            Ok(upgrade) => upgrade.protocols([STREAM]).on_upgrade(|socket| carry(socket, open)),
            Err(rejected) => rejected.into_response(),
        },
        Some(Reply::Held | Reply::Later(_)) | None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    for (name, value) in given {
        response.headers_mut().insert(HeaderName::from_static(name), header::HeaderValue::from_static(value));
    }
    response
}

async fn is_let_in(asks: &Sender<Heard>, head: &Request) -> bool {
    let (reply, answered) = oneshot::channel();
    let _ = asks.send(Heard::Knocked(head.clone(), reply));
    answered.await.unwrap_or(false)
}

async fn carry(mut socket: WebSocket, open: Opening) {
    let Ok(Line { gives, mut takes }) = tokio::task::spawn_blocking(open).await else { return };
    let (give, mut given) = mpsc::channel(1);
    std::thread::spawn(move || {
        for message in gives {
            if give.blocking_send(message).is_err() {
                break;
            }
        }
    });
    let (say, said) = channel();
    std::thread::spawn(move || {
        for message in said {
            takes(message);
        }
    });
    loop {
        tokio::select! {
            message = given.recv() => {
                let sent = match message {
                    Some(Message::Bytes(bytes)) => socket.send(ws::Message::Binary(bytes.into())).await,
                    Some(Message::Text(text)) => socket.send(ws::Message::Text(text.into())).await,
                    None => {
                        let _ = socket.send(ws::Message::Close(None)).await;
                        // D-042
                        while let Some(Ok(_)) = socket.recv().await {}
                        return;
                    }
                };
                if sent.is_err() {
                    return;
                }
            }
            message = socket.recv() => {
                let _ = match message {
                    Some(Ok(ws::Message::Binary(bytes))) => say.send(Message::Bytes(bytes.into())),
                    Some(Ok(ws::Message::Text(text))) => say.send(Message::Text(text.as_str().to_owned())),
                    Some(Ok(ws::Message::Ping(_) | ws::Message::Pong(_))) => Ok(()),
                    Some(Ok(ws::Message::Close(_)) | Err(_)) | None => return,
                };
            }
        }
    }
}

fn given(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    let values: Vec<_> = headers.get_all(name).iter().map(|v| String::from_utf8_lossy(v.as_bytes())).collect();
    (!values.is_empty()).then(|| values.join(", "))
}
