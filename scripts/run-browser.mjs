#!/usr/bin/env node
// scripts/run-browser.mjs <folder>: the browsers one run of the tests shares, for scripts/with-browser, which starts this.
//
// A run has one browser for every `cores` cores of the machine (tests/driver/browser.json, the one place that says it), and
// at least one. This listens on <folder>/ask, a socket only this user can reach. A test connects and writes a line, who it
// is (its process), and is answered with a line of JSON: `{"at": "ws://…"}`, where Playwright's own server lets it into the
// browser it is given, or `{"gone": "<why>"}`. It keeps its connection, on which it is told when that browser ends before
// it. A test is given the browser with the fewest tests in it now, of those the one given the fewest so far, and every
// connection of its own leads to that one. A browser starts when a test is first given to it; one that could not start, or
// that ended early, is never started again and given to no other test while another is left, and with none left every test
// after is told why. It says it listens on stdout, a line. Playwright closes what a test opened when its connection ends, a
// killed test's included. Playwright's own launch-server command does none of this but the start (D-058).
//
// Each browser's server, which hands on all that its tests and it say to each other, has a thread of its own: one for them
// all would fill a core, and more browsers would end no run sooner.
//
// It ends when its stdin does, and closes the browsers then: the signals that end a run reach its whole process group,
// this program too, while its tests may still be in a browser. Exit 0: a browser was started; 3: none was,
// nobody having asked for one or each one asked for having failed to start.
import fs from 'node:fs'
import { createRequire } from 'node:module'
import net from 'node:net'
import os from 'node:os'
import path from 'node:path'
import { createInterface } from 'node:readline'
import { setTimeout } from 'node:timers/promises'
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'

const folder = isMainThread ? process.argv[2] : workerData

// The arguments and the fonts are those of each browser of the tests (tests/src/browser.rs). Its files go where this
// folder goes. macOS's browser draws with the machine's fonts.
const fonts = process.platform === 'linux' ? process.env.PINAX_FONTS || 'none' : null
const { args, cores } = JSON.parse(fs.readFileSync(new URL('../tests/driver/browser.json', import.meta.url), 'utf8'))
const launch = async () => {
  if (fonts && !fs.existsSync(fonts)) throw new Error(`the fonts the flake pins are not there: PINAX_FONTS is ${fonts} (run through scripts/dev)`)
  process.env.TMPDIR = folder
  const { chromium } = createRequire(new URL('../web/package.json', import.meta.url))('playwright-core')
  const env = { PATH: process.env.PATH, HOME: folder, TMPDIR: folder, TZ: 'UTC', LANG: 'C.UTF-8', ...(fonts ? { FONTCONFIG_FILE: fonts } : {}) }
  return chromium.launchServer({ host: '127.0.0.1', args, env, handleSIGINT: false, handleSIGTERM: false, handleSIGHUP: false })
}

// Playwright waits for the browser's main process, which leads a group of its own: what is left of the group is killed,
// and waited for, so nothing writes to the folder once it is removed.
const isWhollyGone = async (leader) => {
  for (let turn = 0; turn < 500; turn++) {
    try {
      process.kill(-leader, 'SIGKILL')
    } catch {
      return
    }
    await setTimeout(10)
  }
}

// A browser's thread: it says where the browser is, or that it is gone and why, and closes it when it is told to.
const serve = async () => {
  try {
    const server = await launch()
    server.on('close', (code, signal) => parentPort.postMessage({ gone: `it ended before the run did (${signal || `exit ${code}`})` }))
    parentPort.once('message', async () => {
      await server.close()
      await isWhollyGone(server.process().pid)
      process.exit()
    })
    parentPort.postMessage({ at: server.wsEndpoint() })
  } catch (e) {
    parentPort.postMessage({ gone: `it did not start: ${e.message}` })
    parentPort.close()
  }
}

const share = () => {
  for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, () => {})
  const start = (browser) =>
    new Promise((started) => {
      const hear = (now) => {
        browser.now = now
        if (now.at) browser.served = true
        for (const asked of now.gone ? browser.told : []) tell(asked, now)
        started()
      }
      browser.thread = new Worker(new URL(import.meta.url), { workerData: folder })
      browser.ended = new Promise((ended) => browser.thread.once('exit', ended))
      browser.thread.on('message', hear).on('error', (e) => hear({ gone: `its server ended: ${e.message}` }))
    })
  const tell = (asked, { at, gone }) => (gone ? asked.end(`${JSON.stringify({ gone })}\n`) : asked.write(`${JSON.stringify({ at })}\n`))
  const browsers = Array.from({ length: Math.max(1, Math.floor(os.availableParallelism() / cores)) }, () => ({ served: false, tests: 0, given: 0, told: new Set() }))
  const least = () => {
    const left = browsers.filter((b) => !b.now?.gone)
    return (left.length ? left : browsers).reduce((a, b) => (b.tests < a.tests || (b.tests === a.tests && b.given < a.given) ? b : a))
  }
  const tests = new Map()
  const letIn = async (asked, who) => {
    const test = tests.get(who) ?? { browser: least(), connections: 0 }
    const { browser } = test
    if (!test.connections++) {
      tests.set(who, test)
      browser.tests++
      browser.given++
    }
    asked.on('close', () => {
      browser.told.delete(asked)
      if (--test.connections) return
      tests.delete(who)
      browser.tests--
    })
    await (browser.started ??= start(browser))
    tell(asked, browser.now)
    if (!asked.destroyed) browser.told.add(asked)
  }
  const listener = net.createServer((asked) => {
    asked.on('error', () => {})
    createInterface({ input: asked }).on('error', () => {}).once('line', (who) => letIn(asked, who))
  })
  listener.listen(path.join(folder, 'ask'), () => console.log('listening'))

  process.stdin.resume().on('close', async () => {
    await Promise.all(browsers.map((browser) => browser.started))
    for (const { thread } of browsers) thread?.postMessage('close')
    await Promise.all(browsers.map((browser) => browser.ended))
    fs.rmSync(folder, { recursive: true, force: true })
    process.exit(browsers.some((browser) => browser.served) ? 0 : 3)
  })
}

if (isMainThread) share()
else await serve()
