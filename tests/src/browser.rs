use std::collections::HashMap;
use std::future::pending;
use std::io::{BufRead as _, BufReader, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use playwright_rs::protocol::{
    ActionCursor, Animations, AriaRole, BrowserContext, BrowserContextOptions, Caret, ClockInstallOptions, ColorScheme,
    EmulateMediaOptions, FilterOptions, FulfillOptions, GetByRoleOptions, KeyboardOptions, Locator, Page, Playwright,
    ReducedMotion, Route, ScreencastSize, ScreencastStartOptions, ScreenshotOptions, ShowActionsOptions,
    ShowActionsStyle, UnrouteBehavior, Viewport, WaitForOptions, WaitForState,
};
use playwright_rs::server::connection::{Connection, ConnectionExt as _};
use playwright_rs::server::transport::WebSocketTransport;
use playwright_rs::{ConnectOverCdpOptions, Error, LaunchOptions, Result, expect, expect_page};
use serde_json::{Value, json};
use tokio::net::UnixStream;
use tokio::sync::watch;
use tokio::time::{interval, timeout};

use crate::hearing::Hearing;
use crate::waiting::{Part, Place, Reading, Source};
use crate::{Heard, LINE_WAIT, SETUP, SetUp, checkout};

pub(crate) const WAIT: Duration = Duration::from_secs(20);

// D-058
const A_MINUTE_BEFORE_IT_STOPS: u64 = 60_000;

const BUSY: &str = "/keeps-the-page-busy";

const TURN: Duration = Duration::from_millis(50);

// D-058
const OF_EACH_BROWSER: &str = include_str!("../driver/browser.json");

const FONTS: &str = "PINAX_FONTS";

const ITS_SERVER: &str = "its server ended";

const A_PRESS: f64 = 1100.0;

// D-074
const MARK: &str = "width: 36px; height: 36px; border-radius: 50%; background: rgb(136 70 28 / 45%); \
                    border: 2px solid rgb(136 70 28); opacity: 0; animation: pw-fade-out 700ms ease-in 550ms";

const RULES: [&str; 5] = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

const WITH_MENU: &str = "[aria-haspopup=\"true\"]";

const HOLDS_THE_FOCUS: &str = ":focus-within, :focus";

const THE_PAGE_ITSELF: &str = "html:not(:has(:is(input, textarea, select, [contenteditable=true]):focus, \
                               :is([role=dialog], [role=menu], [role=listbox]) :focus))";

const WHERE_THE_FOCUS_IS: &str = "document.activeElement?.cloneNode().outerHTML ?? 'nowhere'";

const LEAVES: &str = "(nodes) => nodes.map((node) => {
    const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT)
    const leaves = []
    while (walker.nextNode()) {
        const text = walker.currentNode.textContent.trim()
        if (text && walker.currentNode.parentElement.checkVisibility()) leaves.push(text)
    }
    return leaves
})";

const READ_AND_NEVER_CALLED: &str = "(text) => globalThis.eval(text)";

const LET_RUN: &str = "async (ms) => {
    await globalThis.__pwClock.controller.runFor(ms)
    return Date.now()
}";

const LINGER: &str = "(ms) => new Promise((resolve) => setTimeout(resolve, ms))";

const CLIPBOARD: &str = "async (put) => {
    await navigator.clipboard.writeText(put)
    return navigator.clipboard.readText()
}";

const PASTE_AS_THE_SCREEN_COMES: &str = "async (opens, put) => {
    const screen = () => document.querySelector('[aria-label=\"Agent sessions\"] textarea')
    const there = new Promise((resolve) => {
        const watch = new MutationObserver(() => {
            if (!screen()) return
            watch.disconnect()
            const clipboardData = new DataTransfer()
            clipboardData.setData('text/plain', put)
            screen().dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }))
            resolve(true)
        })
        watch.observe(document.body, { childList: true, subtree: true })
    })
    opens.click()
    return there
}";

const SETTLED_HEIGHT: &str = "async () => {
    await document.fonts.ready
    for (let frame = 0; frame < 2; frame++) await new Promise((resolve) => requestAnimationFrame(resolve))
    return document.documentElement.scrollHeight
}";

const STILL: &str = "(async () => {
    const drawn = () => new Promise((resolve) => {
        const watch = new IntersectionObserver(() => {
            watch.disconnect()
            resolve()
        })
        watch.observe(document.documentElement)
    })
    const moves = (at) => at.playState === 'running' && at.timeline instanceof DocumentTimeline
        && at.effect.getComputedTiming().endTime !== Infinity && at.effect.target.checkVisibility({ visibilityProperty: true })
    for (let look = 0; look < 2; look++) {
        if (document.getAnimations().some(moves)) return false
        await drawn()
    }
    return !document.getAnimations().some(moves)
})()";

const AUDIT: &str = "async ([tags, exclude]) => {
    const only = { runOnly: { type: 'tag', values: tags } }
    const { violations, incomplete, passes } = await globalThis.axe.run({ include: [['html']], exclude }, only)
    const named = (rules) => rules.map((rule) => ({ id: rule.id, at: rule.nodes.map((node) => node.html) }))
    return { violations: named(violations), incomplete: named(incomplete), passes: named(passes) }
}";

pub(crate) type Look<T> = std::result::Result<T, Option<std::result::Result<T, String>>>;

pub(crate) struct Browser {
    driver: Option<Playwright>,
    browser: playwright_rs::Browser,
    of_the_run: Option<UnixStream>,
    why_it_went: OnceLock<String>,
}

pub(crate) struct Window {
    page: Page,
    context: BrowserContext,
    hearing: Arc<Mutex<Hearing>>,
    held: Vec<watch::Sender<()>>,
    gives_up_after: Duration,
}

impl Browser {
    pub(crate) async fn launch(mut env: HashMap<String, String>) -> Result<Browser> {
        env.extend(runs_what_is_pinned());
        let playwright = Playwright::launch().await?;
        let of_each: Value = serde_json::from_str(OF_EACH_BROWSER)?;
        let options = LaunchOptions::new().env(env).args(serde_json::from_value(of_each["args"].clone())?);
        let browser = playwright.chromium().launch_with_options(options).await?;
        Ok(Browser { driver: Some(playwright), browser, of_the_run: None, why_it_went: OnceLock::new() })
    }

    pub(crate) async fn join(asked_on: &Path) -> std::result::Result<Browser, String> {
        runs_what_is_pinned();
        let (at, server) =
            its_address(asked_on).map_err(|why| format!("nothing answers at {}: {why}", asked_on.display()))?;
        let at = at?;
        let browser = reached(&at).await.map_err(|why| why.to_string())?;
        Ok(Browser { driver: None, browser, of_the_run: Some(server), why_it_went: OnceLock::new() })
    }

    pub(crate) async fn of_the_app(at: &str) -> Result<(Browser, Window)> {
        runs_what_is_pinned();
        let playwright = Playwright::launch().await?;
        let options = ConnectOverCdpOptions::new().no_defaults(true);
        let browser = playwright.chromium().connect_over_cdp(at, options).await?;
        let opened = async || {
            for context in browser.contexts() {
                if let Some(page) = context.pages().into_iter().next() {
                    return Ok(Some((page, context)));
                }
            }
            Ok(None)
        };
        let opened = asked_again(LINE_WAIT, opened).await?;
        let (page, context) = opened.ok_or_else(|| Error::ProtocolError("the app opened no window".into()))?;
        let wait = WAIT.as_secs_f64() * 1000.0;
        context.set_default_timeout(wait).await;
        let hearing = Hearing::of(&page, &context).await?;
        let window = Window { page, context, hearing, held: Vec::new(), gives_up_after: WAIT };
        Ok((Browser { driver: Some(playwright), browser, of_the_run: None, why_it_went: OnceLock::new() }, window))
    }

    pub(crate) async fn end(self) -> Result<()> {
        let Some(driver) = self.driver else { return Ok(()) };
        self.browser.close().await?;
        driver.shutdown().await
    }

    // D-058
    pub(crate) async fn while_it_runs<T>(&self, asked: impl Future<Output = T>) -> std::result::Result<T, String> {
        tokio::select! {
            biased;
            said = asked => Ok(said),
            why = self.is_gone() => Err(why),
        }
    }

    async fn is_gone(&self) -> String {
        let Some(server) = &self.of_the_run else { return pending().await };
        if let Some(why) = self.why_it_went.get() {
            return why.clone();
        }
        let mut told = [0; 4096];
        let read = loop {
            let _ = server.readable().await;
            match server.try_read(&mut told) {
                Err(why) if why.kind() == ErrorKind::WouldBlock => continue,
                read => break read.unwrap_or_default(),
            }
        };
        let said = serde_json::from_slice(&told[..read]).ok();
        let why = said.and_then(|said| why_it_is_gone(&said)).unwrap_or(ITS_SERVER.to_owned());
        self.why_it_went.get_or_init(|| why).clone()
    }

    pub(crate) async fn still_answers(&self) -> std::result::Result<(), String> {
        let asked = async {
            let session = self.browser.new_browser_cdp_session().await?;
            session.send("Browser.getVersion", None).await?;
            session.detach().await
        };
        let said = timeout(WAIT, self.while_it_runs(asked)).await;
        let Err(why) = said.map_err(|_| "it no longer answers".to_owned())?? else { return Ok(()) };
        let is_told_why = timeout(WAIT, self.is_gone());
        Err(if self.of_the_run.is_some() { is_told_why.await.unwrap_or(why.to_string()) } else { why.to_string() })
    }

    pub(crate) async fn window(&self, scheme: &str, viewport: Viewport, zone: &str) -> Result<Window> {
        let options = BrowserContextOptions::builder().color_scheme(scheme.to_owned()).viewport(viewport);
        let options = options.timezone_id(zone.to_owned());
        let context = self.browser.new_context_with_options(options.build()).await?;
        let wait = WAIT.as_secs_f64() * 1000.0;
        context.set_default_timeout(wait).await;
        context.set_default_navigation_timeout(wait).await;
        let page = context.new_page().await?;
        let hearing = Hearing::of(&page, &context).await?;
        Ok(Window { page, context, hearing, held: Vec::new(), gives_up_after: WAIT })
    }
}

impl Window {
    pub(crate) fn page(&self) -> &Page {
        &self.page
    }

    pub(crate) async fn is_shut(&self) -> Result<bool> {
        let shut = async || Ok(self.page.is_closed().then_some(()));
        asked_again(self.gives_up_after, shut).await.map(|shut| shut.is_some())
    }

    pub(crate) fn gives_up_after(&mut self, limit: Duration) {
        self.gives_up_after = limit;
    }

    pub(crate) async fn end(self) -> Result<()> {
        self.context.close().await
    }

    pub(crate) async fn end_the_browser(&self) -> Result<()> {
        let session = self.context.new_cdp_session(&self.page).await?;
        session.send("Browser.close", None).await.map(drop)
    }

    fn hearing(&self) -> std::sync::MutexGuard<'_, Hearing> {
        self.hearing.lock().expect("what was heard")
    }

    // D-058
    async fn all_that_came_is_heard(&self) -> Result<()> {
        self.page.evaluate::<Value>("null", ()).await?;
        tokio::spawn(async {}).await.map_err(|e| Error::ProtocolError(e.to_string()))
    }

    async fn forget(&self) -> Result<()> {
        self.all_that_came_is_heard().await?;
        self.hearing().forget();
        Ok(())
    }

    pub(crate) async fn goto(&self, url: &str) -> Result<()> {
        self.forget().await?;
        self.page.goto(url, None).await.map(drop)
    }

    pub(crate) async fn reload(&self) -> Result<()> {
        self.forget().await?;
        self.page.reload(None).await.map(drop)
    }

    pub(crate) async fn traffic(&self) -> Result<Vec<Heard>> {
        self.all_that_came_is_heard().await?;
        let answers = self.hearing().answers();
        let mut heard = Vec::new();
        for answer in answers {
            heard.push(answer.told().await?);
        }
        Ok(heard)
    }

    pub(crate) async fn hears(&self, is_it: impl Fn(&Heard) -> bool) -> Result<Option<Heard>> {
        let held = async || Ok(self.traffic().await?.into_iter().rfind(&is_it));
        asked_again(self.gives_up_after, held).await
    }

    pub(crate) async fn complaints(&self) -> Result<Vec<String>> {
        self.all_that_came_is_heard().await?;
        Ok(self.hearing().complaints())
    }

    // D-058
    pub(crate) async fn read(&self, js: &str) -> Result<Value> {
        self.page.evaluate(READ_AND_NEVER_CALLED, js).await
    }

    pub(crate) async fn until(&self, js: &str) -> Result<Value> {
        let held = async || self.read(js).await.map(|value| is_true(&value).then_some(value));
        asked_again(self.gives_up_after, held).await.map(Option::unwrap_or_default)
    }

    pub(crate) async fn reads(&self, from: &Source) -> Result<Value> {
        Ok(match from {
            Source::Script(js) => self.read(js).await?,
            Source::Text => self.shown().await?.into(),
            Source::Leaves => json!(self.leaves().await?),
            Source::Items(list) => json!(self.items(list).await?),
            Source::Menu => json!(self.menu().await?),
            Source::History => json!(self.history().await?),
        })
    }

    pub(crate) async fn looks<T: 'static>(&self, reading: &Reading<T>) -> Result<T> {
        self.reads(&reading.from).await.map(|value| reading.made(value))
    }

    pub(crate) async fn comes_to<T: 'static>(&self, reading: &Reading<T>, is_it: impl Fn(&T) -> bool) -> Look<T> {
        let last = Mutex::new(None);
        let looks = async || {
            let found = self.looks(reading).await;
            let (held, kept) = match found {
                Ok(found) if is_it(&found) => (Some(found), None),
                found => (None, Some(found.map_err(|why| why.to_string()))),
            };
            *last.lock().expect("the last look") = kept;
            Ok(held)
        };
        let held = asked_again(self.gives_up_after, looks).await.unwrap_or_default();
        held.ok_or_else(|| last.into_inner().expect("the last look"))
    }

    pub(crate) async fn shown(&self) -> Result<String> {
        self.page.evaluate("() => document.body.innerText", ()).await
    }

    fn part(&self, part: &Part) -> Locator {
        match &part.0 {
            Place::Field(label) => self.field(label),
            Place::Role(role, name) => self.role(role, name),
            Place::At(css) => self.page.locator(css),
            Place::Page | Place::Where(_) => self.page.locator(THE_PAGE_ITSELF),
        }
    }

    pub(crate) async fn has_the_focus(&self, part: &Part) -> Result<()> {
        let place = self.part(part);
        let found = match &part.0 {
            Place::Where(js) => {
                let held = is_true(&self.until(js).await?);
                return held.then_some(()).ok_or_else(|| Error::AssertionTimeout(js.clone()));
            }
            Place::Page => place,
            _ => place.and_(&self.page.locator(HOLDS_THE_FOCUS)),
        };
        expect(found).with_timeout(self.gives_up_after).not().to_have_count(0).await
    }

    pub(crate) async fn is_focused(&self, part: &Part) -> Result<()> {
        expect(self.part(part)).with_timeout(self.gives_up_after).to_be_focused().await
    }

    pub(crate) async fn where_the_focus_is(&self) -> Result<Value> {
        self.read(WHERE_THE_FOCUS_IS).await
    }

    pub(crate) async fn focuses(&self, part: &Part) -> Result<()> {
        self.part(part).focus().await
    }

    pub(crate) async fn is_at(&self, url: &str) -> Result<()> {
        expect_page(&self.page).with_timeout(self.gives_up_after).to_have_url(url).await
    }

    pub(crate) async fn is_titled(&self, title: &str) -> Result<()> {
        expect_page(&self.page).with_timeout(self.gives_up_after).to_have_title(title).await
    }

    pub(crate) async fn has_value(&self, part: &Part, value: &str) -> Result<()> {
        expect(self.part(part)).with_timeout(self.gives_up_after).to_have_value(value).await
    }

    pub(crate) async fn has_so_many(&self, part: &Part, count: usize) -> Result<()> {
        expect(self.part(part)).with_timeout(self.gives_up_after).to_have_count(count).await
    }

    pub(crate) async fn says(&self, part: &Part, text: &str) -> Result<()> {
        expect(self.part(part)).with_timeout(self.gives_up_after).to_have_text(text).await
    }

    pub(crate) fn text(&self, text: &str, is_exact: bool) -> Locator {
        self.page.get_by_text(text, is_exact).filter(seen())
    }

    pub(crate) fn role(&self, role: &str, name: &str) -> Locator {
        self.named(role, name).filter(seen())
    }

    pub(crate) fn link_with(&self, text: &str) -> Locator {
        let has = FilterOptions::default().has(self.page.get_by_text(text, true));
        self.page.get_by_role(AriaRole::Link, None).filter(has).filter(seen()).first()
    }

    pub(crate) fn choice(&self, title: &str) -> Locator {
        let begins = format!("xpath=//*[normalize-space((.//text()[normalize-space()])[1]) = \"{title}\"]");
        let choices = self.page.get_by_role(AriaRole::Option, None);
        choices.and_(&self.page.locator(&begins)).filter(seen()).first()
    }

    pub(crate) async fn presses(&self, role: &str, name: &str) -> Result<()> {
        let dialog = self.page.get_by_role(AriaRole::Dialog, None).filter(seen());
        let named = GetByRoleOptions::default().name(name).exact(true);
        let says = FilterOptions::default().has(self.page.get_by_text(name, true));
        let role = aria(role);
        let found = if dialog.count().await? > 0 {
            let asked = dialog.last();
            asked.get_by_role(role, Some(named)).or_(&asked.get_by_role(role, None).filter(says))
        } else {
            self.page.get_by_role(role, Some(named)).or_(&self.page.get_by_role(role, None).filter(says))
        };
        found.filter(seen()).first().click(None).await
    }

    pub(crate) fn button_beside(&self, text: &str) -> Locator {
        let has = FilterOptions::default().has(self.page.get_by_text(text, true));
        let row = self.page.get_by_role(AriaRole::Listitem, None).filter(has).filter(seen());
        row.get_by_role(AriaRole::Button, None).filter(seen()).first()
    }

    pub(crate) async fn writes(&self, label: &str, text: &str, a_letter: Option<Duration>) -> Result<()> {
        self.field(label).click(None).await?;
        self.types(text, a_letter).await
    }

    fn field(&self, label: &str) -> Locator {
        self.page.get_by_label(label, true).and_(&self.page.locator("input, textarea")).filter(seen())
    }

    pub(crate) async fn fills(&self, label: &str, text: &str) -> Result<()> {
        let field = self.field(label);
        field.click(None).await?;
        field.fill(text, None).await
    }

    pub(crate) async fn types(&self, text: &str, a_letter: Option<Duration>) -> Result<()> {
        let typed = a_letter.map(|time| KeyboardOptions::builder().delay(time.as_secs_f64() * 1000.0).build());
        self.page.keyboard().type_text(text, typed).await
    }

    fn named(&self, role: &str, name: &str) -> Locator {
        self.page.get_by_role(aria(role), Some(GetByRoleOptions::default().name(name).exact(true)))
    }

    pub(crate) fn with_menu(&self, row: &str) -> Locator {
        self.page
            .get_by_role(AriaRole::Listitem, None)
            .filter(FilterOptions::default().has(self.page.get_by_text(row, true)))
            .filter(FilterOptions::default().has(self.page.locator(WITH_MENU)))
    }

    pub(crate) fn branch(&self, title: &str) -> Locator {
        self.page
            .get_by_role(AriaRole::Treeitem, None)
            .filter(FilterOptions::default().has(self.page.get_by_text(title, true)))
            .last()
    }

    pub(crate) fn menu_of(&self, row: &str) -> Locator {
        self.with_menu(row).locator(WITH_MENU)
    }

    fn menu_items(&self) -> Locator {
        self.page.get_by_role(AriaRole::Menuitem, None).filter(seen())
    }

    pub(crate) fn menu_item(&self, text: &str) -> Locator {
        self.menu_items().filter(FilterOptions::default().has(self.page.get_by_text(text, true))).first()
    }

    pub(crate) async fn leaves(&self) -> Result<Vec<Vec<String>>> {
        self.page.locator("body").evaluate_all(LEAVES, ()).await
    }

    pub(crate) async fn items(&self, list: &str) -> Result<Vec<Vec<String>>> {
        let list = self.page.get_by_role(AriaRole::List, Some(GetByRoleOptions::default().name(list)));
        list.get_by_role(AriaRole::Listitem, None).evaluate_all(LEAVES, ()).await
    }

    pub(crate) async fn menu(&self) -> Result<Vec<Vec<String>>> {
        self.menu_items().evaluate_all(LEAVES, ()).await
    }

    pub(crate) async fn drag(&self, role: &str, by: i32) -> Result<()> {
        let box_ = self.page.get_by_role(aria(role), None).filter(seen()).bounding_box().await?;
        let box_ = box_.ok_or_else(|| Error::ElementNotFound(role.to_owned()))?;
        let (from, middle) = (box_.x + box_.width / 2.0, box_.y + box_.height / 2.0);
        self.drags_in_steps((from, middle), (f64::from(by), 0.0)).await
    }

    pub(crate) async fn drags(&self, (x, y): (i32, i32), to: (i32, i32)) -> Result<()> {
        self.drags_in_steps((x.into(), y.into()), ((to.0 - x).into(), (to.1 - y).into())).await
    }

    async fn drags_in_steps(&self, (x, y): (f64, f64), by: (f64, f64)) -> Result<()> {
        let mouse = self.page.mouse();
        mouse.move_to(x, y, None).await?;
        mouse.down(None).await?;
        for step in 1..=5 {
            let gone = f64::from(step) / 5.0;
            mouse.move_to(x + by.0 * gone, y + by.1 * gone, None).await?;
        }
        mouse.up(None).await
    }

    pub(crate) async fn may_read_the_clipboard(&self) -> Result<()> {
        self.context.grant_permissions(&["clipboard-read", "clipboard-write"], None).await
    }

    pub(crate) async fn picks_a_file(&self, role: &str, name: &str, file: &Path) -> Result<()> {
        let asked = self.page.expect_file_chooser(None).await?;
        self.role(role, name).click(None).await?;
        asked.wait().await?.set_files(&[file.to_path_buf()]).await
    }

    pub(crate) async fn paste(&self, key: &str, text: &str) -> Result<bool> {
        self.may_read_the_clipboard().await?;
        let held: String = self.page.evaluate(CLIPBOARD, text).await?;
        self.page.keyboard().press(key, None).await?;
        Ok(held == text)
    }

    pub(crate) async fn click_and_paste_at_once(&self, click: &str, text: &str) -> Result<bool> {
        self.page.get_by_text(click, true).evaluate(PASTE_AS_THE_SCREEN_COMES, text).await
    }

    async fn moment(&self, at: &str) -> Result<u64> {
        self.page.evaluate("(at) => new Date(at).getTime()", at).await
    }

    pub(crate) async fn clock_says(&self, at: &str) -> Result<()> {
        self.context.clock().set_fixed_time(self.moment(at).await?).await
    }

    pub(crate) async fn time_stands_still(&self, at: &str) -> Result<()> {
        let (clock, at) = (self.context.clock(), self.moment(at).await?);
        clock.install(ClockInstallOptions::default().time(at - A_MINUTE_BEFORE_IT_STOPS)).await?;
        clock.pause_at(at).await
    }

    // D-058
    pub(crate) async fn time_passes(&self, ms: u32) -> Result<()> {
        let reached = self.page.evaluate(LET_RUN, ms).await?;
        self.context.clock().pause_at(reached).await
    }

    pub(crate) async fn time_goes_on(&self) -> Result<()> {
        self.context.clock().resume().await
    }

    pub(crate) async fn hold_answers(&mut self, path: &str) -> Result<()> {
        let (hold, held) = watch::channel(());
        self.held.push(hold);
        let let_come = move |route: Route| {
            let mut held = held.clone();
            async move {
                let _ = held.changed().await;
                route.continue_(None).await
            }
        };
        self.page.route(&format!("**{path}"), let_come).await
    }

    pub(crate) async fn is_kept_busy(&mut self, then: &str) -> Result<()> {
        let (hold, held) = watch::channel(());
        let (asks, mut asked) = watch::channel(false);
        self.held.push(hold);
        let waits = move |route: Route| {
            let mut held = held.clone();
            asks.send_replace(true);
            async move {
                let _ = held.changed().await;
                route.fulfill(FulfillOptions::builder().status(204).build()).await
            }
        };
        self.page.route(&format!("**{BUSY}"), waits).await?;
        let waits = format!("const waits = new XMLHttpRequest(); waits.open('GET', '{BUSY}', false); waits.send();");
        self.read(&format!("setTimeout(() => {{ {waits} {then} }})")).await?;
        let _ = asked.wait_for(|asked| *asked).await;
        Ok(())
    }

    pub(crate) async fn is_free_again(&mut self) -> Result<()> {
        self.held.clear();
        self.page.unroute_all(Some(UnrouteBehavior::Wait)).await
    }

    pub(crate) async fn is_answered_from(&self, site: &str, base: &str, folder: &Path) -> Result<()> {
        let (under, folder) = (format!("{site}{base}"), folder.to_owned());
        let answers = move |route: Route| {
            let asked = route.request().url().to_owned();
            let path = asked.split(['?', '#']).next().and_then(|asked| asked.strip_prefix(&under)).map(str::to_owned);
            let file = path.map(|path| {
                folder.join(if path.is_empty() || path.ends_with('/') { path + "index.html" } else { path })
            });
            async move {
                let answer = FulfillOptions::builder();
                let answer = match file.and_then(|file| Some((std::fs::read(&file).ok()?, file))) {
                    Some((body, file)) => {
                        let kind = mime_guess::from_path(file).first_or_octet_stream();
                        answer.body(body).content_type(kind.essence_str())
                    }
                    None => answer.status(404).body_string("not found"),
                };
                route.fulfill(answer.build()).await
            }
        };
        self.page.route(&format!("{site}/**"), answers).await
    }

    pub(crate) async fn let_answers_come(&mut self) -> Result<()> {
        self.all_that_came_is_heard().await?;
        self.held.clear();
        self.page.unroute_all(Some(UnrouteBehavior::Wait)).await
    }

    pub(crate) async fn picture(&self, path: &Path, scheme: &str, (width, height): (u32, u32)) -> Result<()> {
        let scheme = if scheme == "dark" { ColorScheme::Dark } else { ColorScheme::Light };
        let still = EmulateMediaOptions::builder().color_scheme(scheme).reduced_motion(ReducedMotion::Reduce).build();
        self.page.emulate_media(still).await?;
        self.page.set_viewport_size(Viewport { width, height }).await?;
        self.page.mouse().move_to(0.0, 0.0, None).await?;
        self.page.evaluate::<Value>("() => scrollTo(0, 0)", ()).await?;
        let whole = height.max(self.settled_height().await?);
        self.page.set_viewport_size(Viewport { width, height: whole }).await?;
        if self.settled_height().await? > whole {
            self.page.set_viewport_size(Viewport { width, height }).await?;
        }
        self.settled_height().await?;
        let whole_page =
            ScreenshotOptions::builder().full_page(true).animations(Animations::Disabled).caret(Caret::Hide).build();
        self.page.screenshot_to_file(path, whole_page).await.map(drop)
    }

    pub(crate) async fn screen(&self, path: &Path) -> Result<()> {
        self.page.screenshot_to_file(path, ScreenshotOptions::builder().caret(Caret::Hide).build()).await.map(drop)
    }

    pub(crate) async fn starts_recording(&self, to: &Path) -> Result<()> {
        let Viewport { width, height } =
            self.page.viewport_size().ok_or_else(|| Error::ProtocolError("a page of no size".into()))?;
        let marked_by = |mark: &str| {
            let style = ShowActionsStyle::default().title("display: none").point(mark);
            ShowActionsOptions::default().cursor(ActionCursor::Pointer).duration(A_PRESS).style(style)
        };
        let film = self.page.screencast();
        film.show_actions(marked_by("display: none")).await?;
        self.page.mouse().move_to(f64::from(width) / 2.0, f64::from(height) / 2.0, None).await?;
        film.show_actions(marked_by(MARK)).await?;
        let size = ScreencastSize { width, height };
        film.start(ScreencastStartOptions::default().size(size).path(to.to_owned())).await
    }

    // D-074
    pub(crate) async fn lingers(&self, time: Duration) -> Result<()> {
        self.page.evaluate::<Value>(LINGER, time.as_secs_f64() * 1000.0).await.map(drop)
    }

    pub(crate) async fn ends_recording(&self) -> Result<()> {
        self.page.screencast().stop().await
    }

    async fn settled_height(&self) -> Result<u32> {
        self.page.evaluate(SETTLED_HEIGHT, ()).await
    }

    pub(crate) async fn history(&self) -> Result<Vec<Vec<String>>> {
        let session = self.context.new_cdp_session(&self.page).await?;
        let held = session.send("Page.getNavigationHistory", None).await?;
        session.detach().await?;
        let entries = held["result"]["entries"].as_array().map(Vec::as_slice).unwrap_or_default();
        let text = |entry: &Value, key: &str| entry[key].as_str().unwrap_or_default().to_owned();
        Ok(entries.iter().map(|entry| vec![text(entry, "url"), text(entry, "title")]).collect())
    }

    pub(crate) async fn cookies(&self) -> Result<Value> {
        Ok(serde_json::to_value(self.context.cookies(None).await?)?)
    }

    pub(crate) async fn stands_still(&self) -> Result<()> {
        let still_moves = || Error::Timeout(format!("the screen still moves after {} s", WAIT.as_secs()));
        is_true(&self.until(STILL).await?).then_some(()).ok_or_else(still_moves)
    }

    pub(crate) async fn audit(&self, but_a_session: bool) -> Result<Value> {
        self.stands_still().await?;
        let axe = std::fs::read_to_string(checkout().join("web/node_modules/axe-core/axe.min.js"))?;
        self.read(&format!("{axe}\n;null")).await?;
        let left_out = if but_a_session { json!([[".xterm"]]) } else { json!([]) };
        self.page.evaluate(AUDIT, json!([RULES, left_out])).await
    }
}

// D-058
async fn reached(at: &str) -> Result<playwright_rs::Browser> {
    let (transport, heard) = WebSocketTransport::connect(at, None).await?;
    let (sender, receiver) = transport.into_parts();
    let connection = Arc::new(Connection::new(sender, receiver, heard));
    let listens = connection.clone();
    tokio::spawn(async move { listens.run().await });
    let root = connection.initialize_playwright().await?;
    let browser = root.initializer()["preLaunchedBrowser"]["guid"].as_str();
    connection.get_typed(browser.ok_or_else(|| Error::ProtocolError("its server lets into no browser".into()))?).await
}

type Address = std::result::Result<String, String>;

fn its_address(asked_on: &Path) -> std::io::Result<(Address, UnixStream)> {
    let server = std::os::unix::net::UnixStream::connect(asked_on)?;
    server.set_read_timeout(Some(LINE_WAIT))?;
    writeln!(&server, "{}", std::process::id())?;
    let mut line = String::new();
    BufReader::new(&server).read_line(&mut line)?;
    let said: Value = serde_json::from_str(&line)?;
    server.set_nonblocking(true)?;
    let address = said["at"].as_str().map(str::to_owned);
    Ok((address.ok_or_else(|| why_it_is_gone(&said).unwrap_or_default()), UnixStream::from_std(server)?))
}

fn why_it_is_gone(said: &Value) -> Option<String> {
    said["gone"].as_str().map(str::to_owned)
}

pub(crate) fn runs_what_is_pinned() -> Option<(String, String)> {
    let set =
        |name: &str| std::env::var_os(name).map(PathBuf::from).set_up(&format!("{name} (run through scripts/dev)"));
    let pinned = [
        ("PLAYWRIGHT_BROWSERS_PATH", set("PINAX_BROWSERS")),
        ("PLAYWRIGHT_DRIVER_PATH", checkout().join("tests/driver")),
    ];
    for (name, pinned) in pinned {
        let real = |path: &Path| path.canonicalize().set_up(&format!("{name}: {}", path.display()));
        assert_eq!(real(&set(name)), real(&pinned), "{SETUP}{name} is the one pinned (run through scripts/dev)");
    }
    for name in ["PLAYWRIGHT_NODE_EXE", "PLAYWRIGHT_CLI_JS"] {
        assert_eq!(std::env::var_os(name), None, "{SETUP}{name} names another driver (run through scripts/dev)");
    }
    cfg!(target_os = "linux").then(|| {
        let fonts = set(FONTS);
        assert!(fonts.is_file(), "{SETUP}{FONTS} names the pinned fonts, not {fonts:?} (run through scripts/dev)");
        ("FONTCONFIG_FILE".to_owned(), fonts.display().to_string())
    })
}

pub(crate) fn hidden() -> WaitForOptions {
    WaitForOptions::builder().state(WaitForState::Hidden).build()
}

fn seen() -> FilterOptions {
    FilterOptions::default().visible(true)
}

fn aria(role: &str) -> AriaRole {
    let known = [
        AriaRole::Button,
        AriaRole::Checkbox,
        AriaRole::Dialog,
        AriaRole::Heading,
        AriaRole::Link,
        AriaRole::Menuitem,
        AriaRole::Menuitemradio,
        AriaRole::Radio,
        AriaRole::Slider,
    ];
    known.into_iter().find(|known| known.as_str() == role).set_up(&format!("{role}, a role the harness knows"))
}

fn is_true(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(held) => *held,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

async fn asked_again<T>(gives_up_after: Duration, asked: impl AsyncFn() -> Result<Option<T>>) -> Result<Option<T>> {
    let mut turns = interval(TURN);
    let until_it_is = async {
        loop {
            turns.tick().await;
            if let Some(held) = asked().await? {
                return Ok(Some(held));
            }
        }
    };
    timeout(gives_up_after, until_it_is).await.unwrap_or(Ok(None))
}
