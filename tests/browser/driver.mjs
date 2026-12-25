import http from 'node:http'
import { createRequire } from 'node:module'
import { createInterface } from 'node:readline'
import { setTimeout as after } from 'node:timers/promises'

const [manifest, browsers] = process.argv.slice(2)
const require = createRequire(manifest)
const WAIT = 20_000
const WCAG = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa']

let browser
let page
let traffic = []
let complaints = []
let shown
let coming
let release

const LEAVES = (nodes) =>
  nodes.map((node) => {
    const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT)
    const leaves = []
    while (walker.nextNode()) {
      const text = walker.currentNode.textContent.trim()
      if (text && walker.currentNode.parentElement.checkVisibility()) leaves.push(text)
    }
    return leaves
  })

async function launched() {
  if (!browser) {
    process.env.PLAYWRIGHT_BROWSERS_PATH = browsers
    browser = await require('playwright-core').chromium.launch()
  }
  return browser
}

function aDocument() {
  const { promise: left, resolve: leave } = Promise.withResolvers()
  return { left, leave }
}

// An answer still coming when its page is left may never be told whole: Playwright then waits for its body for ever. It
// is told as far as it came. One of the page still open has to end.
function heard(response) {
  const request = response.request()
  const [method, url, status] = [request.method(), request.url(), response.status()]
  const opens = request.isNavigationRequest() && request.frame() === page.mainFrame()
  const { left } = opens ? (coming ??= aDocument()) : shown
  const whole = async () => ({
    method,
    url,
    sent: await request.allHeaders(),
    posted: request.postData() ?? '',
    status,
    headers: await response.allHeaders(),
    body: await response.text().catch(() => ''),
  })
  const asFarAsItCame = () => ({ method, url, sent: request.headers(), posted: request.postData() ?? '', status, headers: response.headers(), body: '' })
  return { method, url, told: Promise.race([whole(), left.then(asFarAsItCame)]) }
}

// A page's own moves within its document come here too, and leave nothing: no answer brought them.
function arrived(frame) {
  if (!coming || frame !== page.mainFrame()) return
  shown.leave()
  shown = coming
  coming = undefined
}

async function ended({ method, url, told }) {
  const never = after(WAIT, null, { ref: false }).then(() => {
    throw new Error(`${method} ${url.split('#')[0]}: its answer began and never ended`)
  })
  return Promise.race([told, never])
}

// A stream's opening: the browser's `response` event leaves out a WebSocket's, which its own protocol tells.
async function streams(context) {
  const session = await context.newCDPSession(page)
  const opening = new Map()
  const lower = (headers) => Object.fromEntries(Object.entries(headers).map(([name, value]) => [name.toLowerCase(), value]))
  session.on('Network.webSocketCreated', ({ requestId, url }) => opening.set(requestId, { url }))
  session.on('Network.webSocketWillSendHandshakeRequest', ({ requestId, request }) => {
    opening.get(requestId).sent = lower(request.headers)
  })
  session.on('Network.webSocketHandshakeResponseReceived', ({ requestId, response }) => {
    const { url, sent } = opening.get(requestId)
    const at = url.replace(/^ws/, 'http')
    const told = { method: 'GET', url: at, sent, posted: '', status: response.status, headers: lower(response.headers), body: '' }
    traffic.push({ method: 'GET', url: at, told })
  })
  await session.send('Network.enable')
}

const isDone = (doing) =>
  doing.then(
    () => true,
    () => false,
  )

const rowWithMenu = (title) =>
  page
    .getByRole('listitem')
    .filter({ has: page.getByText(title, { exact: true }) })
    .filter({ has: page.locator('[aria-haspopup="true"]') })

const ops = {
  async open({ url, scheme, width, height }) {
    const context = await (await launched()).newContext({ colorScheme: scheme, viewport: { width, height } })
    context.setDefaultTimeout(WAIT)
    page = await context.newPage()
    traffic = []
    complaints = []
    shown = aDocument()
    coming = undefined
    page.on('response', (response) => traffic.push(heard(response)))
    page.on('framenavigated', arrived)
    page.on('pageerror', (error) => complaints.push(String(error)))
    page.on('console', (message) => message.type() === 'error' && complaints.push(message.text()))
    await streams(context)
    await page.goto(url)
  },
  reload() {
    traffic = []
    complaints = []
    return page.reload().then(() => null)
  },
  goto({ url }) {
    traffic = []
    complaints = []
    return page.goto(url).then(() => null)
  },
  shows: ({ text }) =>
    page
      .getByText(text)
      .filter({ visible: true })
      .first()
      .waitFor()
      .then(
        () => true,
        () => false,
      ),
  gone: ({ text }) =>
    page
      .getByText(text)
      .filter({ visible: true })
      .first()
      .waitFor({ state: 'hidden' })
      .then(
        () => true,
        () => false,
      ),
  text: () => page.evaluate(() => document.body.innerText),
  leaves: () => page.locator('body').evaluateAll(LEAVES),
  items: ({ list }) => page.getByRole('list', { name: list }).getByRole('listitem').evaluateAll(LEAVES),
  async lists({ list, items }) {
    const wanted = JSON.stringify(items)
    for (const end = Date.now() + WAIT; Date.now() < end; await page.waitForTimeout(50)) {
      if (JSON.stringify(await ops.items({ list })) === wanted) return true
    }
    return false
  },
  press: ({ key }) => page.keyboard.press(key).then(() => null),
  click: ({ text }) => page.getByText(text, { exact: true }).filter({ visible: true }).click().then(() => null),
  offers: ({ role, name }) => isDone(page.getByRole(role, { name, exact: true }).filter({ visible: true }).waitFor()),
  // What has this role and this name, clicked as a person's pointer does it.
  choose: ({ role, name }) => isDone(page.getByRole(role, { name, exact: true }).filter({ visible: true }).click()),
  point: ({ row }) => isDone(row === null ? page.mouse.move(0, 0) : rowWithMenu(row).hover()),
  menu: ({ row }) => isDone(rowWithMenu(row).locator('[aria-haspopup="true"]').click()),
  fill: ({ label, text }) => isDone(page.getByLabel(label, { exact: true }).fill(text)),
  keys: ({ text }) => page.keyboard.type(text).then(() => null),
  async paste({ text, key }) {
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write'])
    const held = await page.evaluate(async (put) => {
      await navigator.clipboard.writeText(put)
      return navigator.clipboard.readText()
    }, text)
    await page.keyboard.press(key)
    return held === text
  },
  // In the turn that puts the screen on the page, so before any byte of the session can have reached it.
  pasteAtOnce: ({ click, text }) =>
    page.getByText(click, { exact: true }).evaluate(async (opens, put) => {
      const screen = () => document.querySelector('[aria-label="Agent sessions"] textarea')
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
    }, text),
  // What the page's own clock says, its timers running on.
  clock: ({ at }) => page.clock.setFixedTime(at).then(() => null),
  // The page's clock and its timers stand still, from its next load on, until time is let pass.
  async stand({ at }) {
    await page.clock.install({ time: at })
    await page.clock.pauseAt(at)
    return null
  },
  pass: ({ ms }) => page.clock.runFor(ms).then(() => null),
  // Every answer to a path waits, over a load of the page too, until it is let come.
  async hold({ path }) {
    const { promise: held, resolve } = Promise.withResolvers()
    release = resolve
    await page.route(`**${path}`, async (route) => {
      await held
      await route.continue()
    })
    return null
  },
  async letCome() {
    release()
    await page.unrouteAll({ behavior: 'wait' })
    return null
  },
  resize: ({ width, height }) => page.setViewportSize({ width, height }).then(() => null),
  // The whole page, as a person comes to it: from its top, nothing under the pointer, nothing blinking. The window is made
  // as tall as the page, so what is fixed to its foot is drawn at the foot, never across the middle; a page that grows
  // with the window is drawn whole from the window as it was.
  async picture({ path, scheme, width, height }) {
    const settled = () =>
      page.evaluate(async () => {
        await document.fonts.ready
        for (let frame = 0; frame < 2; frame++) await new Promise((resolve) => requestAnimationFrame(resolve))
        return document.documentElement.scrollHeight
      })
    await page.emulateMedia({ colorScheme: scheme, reducedMotion: 'reduce' })
    await page.setViewportSize({ width, height })
    await page.mouse.move(0, 0)
    await page.evaluate(() => scrollTo(0, 0))
    const whole = Math.max(height, await settled())
    await page.setViewportSize({ width, height: whole })
    if ((await settled()) > whole) await page.setViewportSize({ width, height })
    await settled()
    await page.screenshot({ path, fullPage: true, animations: 'disabled', caret: 'hide' })
    return null
  },
  // Asked again and again from outside: the app's content policy lets no script of the page's own evaluate a text.
  async until({ js }) {
    for (const end = Date.now() + WAIT; Date.now() < end; await page.waitForTimeout(50)) {
      const held = await page.evaluate(js)
      if (held) return held
    }
    return null
  },
  follow: ({ link }) =>
    page
      .getByRole('link', { name: link, exact: true })
      .filter({ visible: true })
      .first()
      .click()
      .then(
        () => true,
        () => false,
      ),
  back: () => page.goBack().then(() => null),
  async history() {
    const session = await page.context().newCDPSession(page)
    const { entries } = await session.send('Page.getNavigationHistory')
    await session.detach()
    return entries.map(({ url, title }) => [url, title])
  },
  eval: ({ js }) => page.evaluate(js).then((value) => value ?? null),
  cookies: () => page.context().cookies(),
  traffic: () => Promise.all(traffic.map(ended)),
  complaints: async () => complaints,
  async audit() {
    await page.evaluate(require('axe-core').source)
    return page.evaluate(async (tags) => {
      const { violations, incomplete, passes } = await globalThis.axe.run({ runOnly: { type: 'tag', values: tags } })
      const named = (rules) => rules.map((rule) => ({ id: rule.id, at: rule.nodes.map((node) => node.html) }))
      return { violations: named(violations), incomplete: named(incomplete), passes: named(passes) }
    }, WCAG)
  },
  request: ({ url, method, headers, body }) =>
    new Promise((resolve) => {
      const request = http.request(url, { method, headers, agent: false }, async (response) => {
        const chunks = []
        for await (const chunk of response) chunks.push(chunk)
        resolve({ status: response.statusCode, headers: response.headers, body: Buffer.concat(chunks).toString() })
      })
      request.on('upgrade', (response, socket) => {
        socket.destroy()
        resolve({ status: response.statusCode, headers: response.headers, body: '' })
      })
      request.setTimeout(WAIT, () => request.destroy(new Error('no answer')))
      request.on('error', (error) => resolve({ refused: error.code ?? String(error) }))
      request.end(body)
    }),
}

for await (const line of createInterface({ input: process.stdin })) {
  const { op, ...given } = JSON.parse(line)
  const said = await ops[op](given).then(
    (value) => ({ value: value ?? null }),
    (error) => ({ error: String(error) }),
  )
  process.stdout.write(`${JSON.stringify(said)}\n`)
}
await browser?.close()
