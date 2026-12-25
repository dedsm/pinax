use std::time::Duration;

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

async fn goes_between(mut browser: TcpStream, by: Duration) -> std::io::Result<()> {
    let to = asked_for(&mut browser).await?;
    let app = TcpStream::connect(to).await;
    let refused = u8::from(app.is_err()) * 5;
    browser.write_all(&[5, refused, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
    let (from_app, mut to_app) = app?.into_split();
    let (mut from_browser, to_browser) = browser.into_split();
    tokio::spawn(comes_late(from_app, to_browser, by));
    copy(&mut from_browser, &mut to_app).await?;
    to_app.shutdown().await
}

async fn asked_for(browser: &mut TcpStream) -> std::io::Result<(String, u16)> {
    let ways = browser.read_u16().await?.to_be_bytes()[1];
    browser.read_exact(&mut vec![0; ways.into()]).await?;
    browser.write_all(&[5, 0]).await?;
    let kind = browser.read_u32().await?.to_be_bytes()[3];
    let host = match kind {
        1 => std::net::Ipv4Addr::from(browser.read_u32().await?).to_string(),
        4 => std::net::Ipv6Addr::from(browser.read_u128().await?).to_string(),
        _ => {
            let mut name = vec![0; browser.read_u8().await?.into()];
            browser.read_exact(&mut name).await?;
            String::from_utf8_lossy(&name).into_owned()
        }
    };
    Ok((host, browser.read_u16().await?))
}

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
