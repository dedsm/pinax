use std::error::Error;
use std::time::Duration;

use fast_socks5::ReplyError;
use fast_socks5::server::Socks5ServerProtocol;
use playwright_rs::protocol::ProxySettings;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, copy};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::{Instant, sleep_until};

use crate::{SETUP, SetUp};

pub(crate) const LATE: &str = "PINAX_SPEC_LATE";

const LOOPBACK_TOO: &str = "<-loopback>";

pub fn left_out_with_late_answers(why: &str) {
    assert_eq!(
        std::env::var_os(LATE),
        None,
        "{SETUP}left out with late answers, since {why} (run through scripts/dev)"
    );
}

pub(crate) fn by(said: &str) -> Duration {
    Duration::from_millis(said.parse().set_up(&format!("{LATE}, how many milliseconds late: {said:?}")))
}

// D-058
pub(crate) fn a_way_that_brings_answers_late(by: Duration) -> std::io::Result<ProxySettings> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let at = listener.local_addr()?;
    listener.set_nonblocking(true)?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    std::thread::spawn(move || {
        runtime.block_on(async {
            let listener = TcpListener::from_std(listener).expect("the port it listens on");
            while let Ok((browser, _)) = listener.accept().await {
                tokio::spawn(goes_between(browser, by));
            }
        });
    });
    Ok(ProxySettings::new(format!("socks5://{at}")).bypass(LOOPBACK_TOO))
}

async fn goes_between(browser: TcpStream, by: Duration) -> Result<(), Box<dyn Error + Send + Sync>> {
    let (asked, _, to) = Socks5ServerProtocol::accept_no_auth(browser).await?.read_command().await?;
    let Ok(app) = TcpStream::connect(to.into_string_and_port()).await else {
        return Ok(asked.reply_error(&ReplyError::ConnectionRefused).await?);
    };
    let browser = asked.reply_success(app.local_addr()?).await?;
    let (from_app, mut to_app) = app.into_split();
    let (mut from_browser, to_browser) = browser.into_split();
    tokio::spawn(comes_late(from_app, to_browser, by));
    copy(&mut from_browser, &mut to_app).await?;
    Ok(to_app.shutdown().await?)
}

// D-058
#[expect(clippy::disallowed_methods, reason = "a late answer is late by the real clock, and no assertion reads it")]
async fn comes_late(mut from: OwnedReadHalf, mut to: OwnedWriteHalf, by: Duration) {
    let (send, mut sent) = unbounded_channel();
    tokio::spawn(async move {
        let mut held = vec![0; 64 * 1024];
        while let Ok(read @ 1..) = from.read(&mut held).await {
            if send.send((Instant::now() + by, held[..read].to_vec())).is_err() {
                break;
            }
        }
        let _ = send.send((Instant::now() + by, Vec::new()));
    });
    while let Some((due, bytes)) = sent.recv().await {
        sleep_until(due).await;
        if bytes.is_empty() || to.write_all(&bytes).await.is_err() {
            break;
        }
    }
    let _ = to.shutdown().await;
}
