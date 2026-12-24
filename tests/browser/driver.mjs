import http from 'node:http'
import { createRequire } from 'node:module'
import { createInterface } from 'node:readline'

const [manifest, browsers] = process.argv.slice(2)
const require = createRequire(manifest)
const WAIT = 20_000
const WCAG = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa']

let browser
let page
let traffic = []
let complaints = []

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

async function heard(response) {
  const request = response.request()
  return {
    method: request.method(),
    url: request.url(),
    sent: await request.allHeaders(),
    status: response.status(),
    headers: await response.allHeaders(),
    body: await response.text().catch(() => ''),
  }
}

const ops = {
  async open({ url, scheme, width, height }) {
    const context = await (await launched()).newContext({ colorScheme: scheme, viewport: { width, height } })
    context.setDefaultTimeout(WAIT)
    page = await context.newPage()
    traffic = []
    complaints = []
    page.on('response', (response) => traffic.push(heard(response)))
    page.on('pageerror', (error) => complaints.push(String(error)))
    page.on('console', (message) => message.type() === 'error' && complaints.push(message.text()))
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
  press: ({ key }) => page.keyboard.press(key).then(() => null),
  click: ({ text }) => page.getByText(text, { exact: true }).filter({ visible: true }).click().then(() => null),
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
  traffic: () => Promise.all(traffic),
  complaints: async () => complaints,
  async audit() {
    await page.evaluate(require('axe-core').source)
    return page.evaluate(async (tags) => {
      const { violations, incomplete, passes } = await globalThis.axe.run({ runOnly: { type: 'tag', values: tags } })
      const named = (rules) => rules.map((rule) => ({ id: rule.id, at: rule.nodes.map((node) => node.html) }))
      return { violations: named(violations), incomplete: named(incomplete), passes: named(passes) }
    }, WCAG)
  },
  request: ({ url, method, headers }) =>
    new Promise((resolve) => {
      const request = http.request(url, { method, headers, agent: false }, async (response) => {
        const chunks = []
        for await (const chunk of response) chunks.push(chunk)
        resolve({ status: response.statusCode, headers: response.headers, body: Buffer.concat(chunks).toString() })
      })
      request.setTimeout(WAIT, () => request.destroy(new Error('no answer')))
      request.on('error', (error) => resolve({ refused: error.code ?? String(error) }))
      request.end()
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
