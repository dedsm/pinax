use std::collections::{BTreeMap, HashMap};
use std::future::{Ready, ready};
use std::sync::{Arc, Mutex};

use hyper::Uri;
use playwright_rs::protocol::{BrowserContext, ConsoleMessage, Frame, Page, Request, Response, ResponseObject};
use playwright_rs::{Error, Result};
use serde_json::Value;
use tokio::sync::watch;
use tokio::time::timeout;

use crate::Heard;
use crate::browser::WAIT;

const TEXT: u64 = 1;

const FILES: &str = "/assets/";

type Document = watch::Sender<()>;

type Told = Option<std::result::Result<Heard, String>>;

#[derive(Default)]
pub(crate) struct Hearing {
    asked: Vec<Request>,
    answers: Vec<Answer>,
    complaints: Vec<String>,
    shown: Document,
    coming: Option<Document>,
    streams: HashMap<String, Stream>,
}

#[derive(Clone)]
pub(crate) struct Answer {
    what: String,
    told: watch::Receiver<Told>,
    unread: Option<(Request, Response)>,
}

#[derive(Default)]
struct Stream {
    url: String,
    sent: Vec<(String, String)>,
    tell: watch::Sender<Told>,
}

fn told_to<T: 'static>(
    hearing: &Arc<Mutex<Hearing>>,
    tell: fn(&mut Hearing, T),
) -> impl Fn(T) -> Ready<Result<()>> + Send + Sync + 'static {
    let hearing = Arc::clone(hearing);
    move |event| {
        tell(&mut hearing.lock().expect("what was heard"), event);
        ready(Ok(()))
    }
}

impl Hearing {
    pub(crate) async fn of(page: &Page, context: &BrowserContext) -> Result<Arc<Mutex<Hearing>>> {
        let hearing = Arc::default();
        page.on_request(told_to(&hearing, |hearing, request| hearing.asked.push(request))).await?;
        page.on_response(told_to(&hearing, Hearing::answered)).await?;
        page.on_framenavigated(told_to(&hearing, Hearing::arrived)).await?;
        page.on_pageerror(told_to(&hearing, |hearing, error| hearing.complaints.push(error))).await?;
        page.on_console(told_to(&hearing, Hearing::printed)).await?;
        let session = context.new_cdp_session(page).await?;
        session.on("Network.webSocketCreated", told_to(&hearing, Hearing::stream_created));
        session.on("Network.webSocketWillSendHandshakeRequest", told_to(&hearing, Hearing::stream_asked));
        session.on("Network.webSocketHandshakeResponseReceived", told_to(&hearing, Hearing::stream_answered));
        session.on("Network.webSocketFrameReceived", told_to(&hearing, Hearing::stream_said));
        session.send("Network.enable", None).await?;
        Ok(hearing)
    }

    pub(crate) fn forget(&mut self) {
        self.answers.clear();
        self.complaints.clear();
    }

    pub(crate) fn answers(&self) -> Vec<Answer> {
        self.answers.clone()
    }

    pub(crate) fn complaints(&self) -> Vec<String> {
        self.complaints.clone()
    }

    fn printed(&mut self, message: ConsoleMessage) {
        if message.type_() == "error" {
            self.complaints.push(message.text().to_owned());
        }
    }

    // D-058
    fn answered(&mut self, had: ResponseObject) {
        let of_it = |request: &Request| {
            let answer = request.existing_response()?;
            (answer.url() == had.url() && answer.status() == had.status()).then_some(answer)
        };
        let found = self.asked.iter().enumerate().find_map(|(at, request)| Some((at, of_it(request)?)));
        let (tell, told) = watch::channel(None);
        let Some((at, response)) = found else {
            tell.send_replace(Some(Err(format!("{}: an answer to no request", had.url()))));
            return self.answers.push(Answer { what: had.url().to_owned(), told, unread: None });
        };
        let request = self.asked.remove(at);
        let what = format!("{} {}", request.method(), request.url().split('#').next().unwrap_or_default());
        if is_a_file_of_the_app(&request) {
            return self.answers.push(Answer { what, told, unread: Some((request, response)) });
        }
        self.answers.push(Answer { what, told, unread: None });
        let opens = request.is_navigation_request() && request.frame().is_some_and(|frame| is_the_page(&frame));
        let document = if opens { self.coming.get_or_insert_default() } else { &self.shown };
        let mut left = document.subscribe();
        tokio::spawn(async move {
            let heard = tokio::select! {
                whole = whole(&request, &response) => whole.map_err(|e| e.to_string()),
                _ = left.changed() => Ok(as_far_as_it_came(&request, &response)),
            };
            tell.send_replace(Some(heard));
        });
    }

    fn arrived(&mut self, frame: Frame) {
        if is_the_page(&frame)
            && let Some(document) = self.coming.take()
        {
            self.shown = document;
        }
    }

    fn stream_created(&mut self, event: Value) {
        let url = event["url"].as_str().unwrap_or_default();
        let url = url.strip_prefix("ws").map(|rest| format!("http{rest}")).unwrap_or_else(|| url.to_owned());
        self.streams.insert(id(&event), Stream { url, ..Stream::default() });
    }

    fn stream_asked(&mut self, event: Value) {
        if let Some(stream) = self.streams.get_mut(&id(&event)) {
            stream.sent = lower(&event["request"]["headers"]).into_iter().collect();
        }
    }

    fn stream_answered(&mut self, event: Value) {
        let Some(stream) = self.streams.get(&id(&event)) else { return };
        let answer = &event["response"];
        stream.tell.send_replace(Some(Ok(Heard {
            method: "GET".to_owned(),
            url: stream.url.clone(),
            sent: stream.sent.clone(),
            posted: String::new(),
            status: answer["status"].as_u64().unwrap_or_default(),
            headers: headers(lower(&answer["headers"])),
            body: String::new(),
        })));
        self.answers.push(Answer { what: format!("GET {}", stream.url), told: stream.tell.subscribe(), unread: None });
    }

    fn stream_said(&mut self, event: Value) {
        let said = &event["response"];
        if let Some(stream) = self.streams.get(&id(&event))
            && said["opcode"].as_u64() == Some(TEXT)
        {
            stream.tell.send_modify(|told| {
                if let Some(Ok(heard)) = told {
                    heard.body.push_str(said["payloadData"].as_str().unwrap_or_default());
                    heard.body.push('\n');
                }
            });
        }
    }
}

impl Answer {
    pub(crate) async fn told(mut self) -> Result<Heard> {
        let what = self.what;
        if let Some((request, response)) = self.unread {
            let read = timeout(WAIT, read_now(&request, &response)).await;
            let read = read.map_err(|_| Error::Timeout(format!("{what}: it was never read")))?;
            return read.map_err(|e| Error::ProtocolError(format!("{what}: {e}")));
        }
        let told = timeout(WAIT, self.told.wait_for(Option::is_some)).await;
        let told = told.map_err(|_| Error::Timeout(format!("{what}: its answer began and never ended")))?;
        let told = told.map_err(|e| Error::ProtocolError(format!("{what}: {e}")))?.clone();
        told.expect("an answer told").map_err(|e| Error::ProtocolError(format!("{what}: {e}")))
    }
}

async fn whole(request: &Request, response: &Response) -> Result<Heard> {
    let (sent, received) = (request.all_headers().await?, response.all_headers().await?);
    let body = text(response).await.unwrap_or_default();
    Ok(heard(request, response, sent, received, body))
}

async fn read_now(request: &Request, response: &Response) -> Result<Heard> {
    let (sent, received) = (request.all_headers().await?, response.all_headers().await?);
    Ok(heard(request, response, sent, received, text(response).await?))
}

async fn text(response: &Response) -> Result<String> {
    response.body().await.map(|body| String::from_utf8_lossy(&body).into_owned())
}

fn as_far_as_it_came(request: &Request, response: &Response) -> Heard {
    heard(request, response, request.headers(), response.headers().clone(), String::new())
}

fn heard(
    request: &Request,
    response: &Response,
    sent: HashMap<String, String>,
    received: HashMap<String, String>,
    body: String,
) -> Heard {
    Heard {
        method: request.method(),
        url: request.url(),
        sent: sent.into_iter().collect::<BTreeMap<_, _>>().into_iter().collect(),
        posted: request.post_data().unwrap_or_default(),
        status: response.status().into(),
        headers: headers(received),
        body,
    }
}

pub(crate) fn headers(held: impl IntoIterator<Item = (String, String)>) -> Value {
    held.into_iter().map(|(name, value)| (name, Value::from(value))).collect()
}

fn lower(headers: &Value) -> BTreeMap<String, String> {
    let held = headers.as_object().into_iter().flatten();
    held.map(|(name, value)| (name.to_lowercase(), value.as_str().unwrap_or_default().to_owned())).collect()
}

fn id(event: &Value) -> String {
    event["requestId"].as_str().unwrap_or_default().to_owned()
}

fn is_a_file_of_the_app(request: &Request) -> bool {
    request.url().parse::<Uri>().is_ok_and(|url| url.path().starts_with(FILES))
}

fn is_the_page(frame: &Frame) -> bool {
    frame.parent_frame().is_none()
}
