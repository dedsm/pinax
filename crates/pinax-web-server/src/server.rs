use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::mpsc::{Receiver, Sender, channel};

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use pinax_web::answer::{Answer, HEADERS, Request};
use tokio::net::TcpListener;
use tokio::runtime::{Builder, Runtime};
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::oneshot;

type Asked = (Request, oneshot::Sender<Answer>);

pub struct Listening {
    runtime: Runtime,
    listener: TcpListener,
    ends: [Signal; 2],
    port: u16,
}

pub fn listen(port: Option<u16>) -> io::Result<Listening> {
    let runtime = Builder::new_current_thread().enable_io().build()?;
    let (listener, ends) = runtime.block_on(async {
        let ends = [signal(SignalKind::interrupt())?, signal(SignalKind::terminate())?];
        let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port.unwrap_or(0)));
        io::Result::Ok((TcpListener::bind(at).await?, ends))
    })?;
    let port = listener.local_addr()?.port();
    Ok(Listening { runtime, listener, ends, port })
}

impl Listening {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn serve(self, answer: &mut dyn FnMut(&Request) -> Answer, interrupted: fn() -> !) -> io::Error {
        let Listening { runtime, listener, ends: [mut interrupt, mut terminate], .. } = self;
        let (asks, asked): (Sender<Asked>, Receiver<Asked>) = channel();
        let app = Router::new().fallback(ask).with_state(asks);
        let server = std::thread::spawn(move || {
            runtime.block_on(async {
                tokio::select! {
                    served = axum::serve(listener, app) => served,
                    _ = interrupt.recv() => interrupted(),
                    _ = terminate.recv() => interrupted(),
                }
            })
        });
        for (request, reply) in asked {
            if !reply.is_closed() {
                let _ = reply.send(answer(&request));
            }
        }
        let served = server.join().unwrap_or(Ok(()));
        served.err().unwrap_or_else(|| io::Error::other("the server ended"))
    }
}

async fn ask(State(asks): State<Sender<Asked>>, method: Method, uri: Uri, headers: HeaderMap) -> Response {
    let request = Request {
        method: method.to_string(),
        path: uri.path().to_owned(),
        query: uri.query().map(str::to_owned),
        host: given(&headers, header::HOST),
        origin: given(&headers, header::ORIGIN),
        authorization: given(&headers, header::AUTHORIZATION),
    };
    let (reply, answered) = oneshot::channel();
    let _ = asks.send((request, reply));
    let mut response = match answered.await {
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

fn given(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    let values: Vec<_> = headers.get_all(name).iter().map(|v| String::from_utf8_lossy(v.as_bytes())).collect();
    (!values.is_empty()).then(|| values.join(", "))
}
