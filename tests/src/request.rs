use std::collections::BTreeMap;
use std::io::{Error, ErrorKind};

use http_body_util::{BodyExt as _, Full};
use hyper::body::Bytes;
use hyper::client::conn::http1;
use hyper::header::{CONNECTION, HOST, HeaderValue};
use hyper::{Request, Uri};
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::Heard;
use crate::browser::WAIT;
use crate::hearing::headers;

fn refusal(error: Error) -> String {
    match error.kind() {
        ErrorKind::ConnectionRefused => "ECONNREFUSED".to_owned(),
        _ => error.to_string(),
    }
}

pub(crate) async fn request(method: &str, url: &str, sent: &[(String, String)], body: &str) -> Result<Heard, String> {
    timeout(WAIT, answer(method, url, sent, body)).await.unwrap_or_else(|_| Err("no answer".to_owned()))
}

async fn answer(method: &str, url: &str, sent: &[(String, String)], body: &str) -> Result<Heard, String> {
    let at: Uri = url.parse().map_err(|e| format!("{url}: {e}"))?;
    let authority = at.authority().ok_or_else(|| format!("{url}: no host"))?.as_str();
    let mut asked = Request::builder().method(method).uri(at.path_and_query().map_or("/", |path| path.as_str()));
    for (name, value) in sent {
        asked = asked.header(name, value);
    }
    let mut asked = asked.body(Full::new(Bytes::from(body.to_owned()))).map_err(|e| e.to_string())?;
    let host = authority.parse().map_err(|_| format!("{authority}: no host"))?;
    asked.headers_mut().entry(HOST).or_insert(host);
    asked.headers_mut().entry(CONNECTION).or_insert(HeaderValue::from_static("close"));

    let stream = TcpStream::connect(authority).await.map_err(refusal)?;
    let (mut client, connection) = http1::handshake(TokioIo::new(stream)).await.map_err(|e| e.to_string())?;
    let connection = tokio::spawn(connection);
    let response = client.send_request(asked).await.map_err(|e| e.to_string())?;
    let (answered, received_body) = response.into_parts();
    let said = received_body.collect().await.map_err(|e| e.to_string())?.to_bytes();
    connection.abort();
    let text = |value: &HeaderValue| String::from_utf8_lossy(value.as_bytes()).into_owned();
    let mut received = BTreeMap::<String, String>::new();
    for (name, value) in &answered.headers {
        let held = received.entry(name.as_str().to_owned()).or_default();
        if !held.is_empty() {
            held.push_str(", ");
        }
        held.push_str(&text(value));
    }
    Ok(Heard {
        method: method.to_owned(),
        url: url.to_owned(),
        sent: sent.to_vec(),
        posted: body.to_owned(),
        status: answered.status.as_u16().into(),
        headers: headers(received),
        body: String::from_utf8_lossy(&said).into_owned(),
    })
}
