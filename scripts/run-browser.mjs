#!/usr/bin/env node
// scripts/run-browser.mjs <folder>: the browser one run of the tests shares, for scripts/with-browser, which starts this.
//
// It listens on <folder>/ask, a socket only this user can reach, and answers each connection with a line of JSON:
// `{"at": "ws://…"}`, where Playwright's own server lets a test into the browser, or `{"gone": "<why>"}`. A test keeps
// its connection, on which it is told when the browser ends before it. The first to ask starts the browser; one that
// could not start, or that ended early, is never started again, so every test after is told the same. It says it listens
// on stdout, a line. Playwright closes what a test opened when its connection ends, a killed test's included. Playwright's
// own launch-server command does none of this but the start (D-058).
//
// It ends when its stdin does, and closes the browser then: the signals that end a run reach its whole process group,
// this program too, while its tests may still be in the browser. Exit 0: a browser was started; 3: none was,
// nobody having asked for one or the one asked for having failed to start.
import fs from 'node:fs'
import { createRequire } from 'node:module'
import net from 'node:net'
import path from 'node:path'
import { setTimeout } from 'node:timers/promises'

const folder = process.argv[2]
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, () => {})

// The arguments are those of each browser of the tests (tests/src/browser.rs). Its files go where this folder goes.
const { args } = JSON.parse(fs.readFileSync(new URL('../tests/driver/browser.json', import.meta.url), 'utf8'))
const start = async () => {
  process.env.TMPDIR = folder
  const { chromium } = createRequire(new URL('../web/package.json', import.meta.url))('playwright-core')
  const env = { PATH: process.env.PATH, HOME: folder, TMPDIR: folder, TZ: 'UTC', LANG: 'C.UTF-8' }
  const server = await chromium.launchServer({ host: '127.0.0.1', args, env, handleSIGINT: false, handleSIGTERM: false, handleSIGHUP: false })
  const browser = { server, at: server.wsEndpoint() }
  server.on('close', (code, signal) => {
    browser.gone = `it ended before the run did (${signal || `exit ${code}`})`
    for (const asked of told) tell(asked, browser)
  })
  return browser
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

let started = null
const told = new Set()
const tell = (asked, { at, gone }) => (gone ? asked.end(`${JSON.stringify({ gone })}\n`) : asked.write(`${JSON.stringify({ at })}\n`))
const listener = net.createServer(async (asked) => {
  asked.on('error', () => {}).on('close', () => told.delete(asked))
  started ??= start().catch((e) => ({ gone: `it did not start: ${e.message}` }))
  tell(asked, await started)
  told.add(asked)
})
listener.listen(path.join(folder, 'ask'), () => console.log('listening'))

process.stdin.resume().on('close', async () => {
  const browser = await started
  await browser?.server?.close()
  if (browser?.server) await isWhollyGone(browser.server.process().pid)
  fs.rmSync(folder, { recursive: true, force: true })
  process.exit(browser?.server ? 0 : 3)
})
