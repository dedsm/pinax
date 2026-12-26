// send.mjs: the one command that takes a gated change to main (D-069). It sends HEAD to the change's pull request as a
// draft, starts every reviewer the change calls, and what of `--nix` runs here, each a process of its own beside CI, says
// each result as it comes, and ends when all have answered: with one list to answer when anything came back, or with the
// change merged when nothing did, whichever answered last. At the config's ci.timeout it ends naming what has not
// answered, and the same command takes the round up again: a reviewer goes on after it, and none is started twice.
//
// It decides nothing: what is owed is the state's (brief.mjs), read again at every look, and each step is the one the loop
// runs alone (review run, push, ci, land), its record and its event the same.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { CI_FIRST, MAC_PATHS, ciAt, macPathsDue, reviewRecords, sentAt, state } from './brief.mjs'
import { treeAt } from './design.mjs'
import { ci, jobText, land, push } from './gate.mjs'
import {
  HERE,
  Stop,
  alive,
  config,
  currentStory,
  dirty,
  event,
  fetchBase,
  forget,
  head,
  launch,
  now,
  readBrief,
  readJson,
  recordAt,
  recordFile,
  recordsOf,
  refuse,
  reviewing,
  top,
  treeOf,
  writeJson,
} from './lib.mjs'

const RUNNING = 'running-mac-paths.json'

// What of a done check's `--nix` CI does not run, on the head the pull request holds: in the checkout when that is its
// tree, clean, else in a clone of its own. Kept by the head's tree, and only when what it read was that tree to its end.
export const macPaths = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const sent = sentAt(dir, head(root))
  if (!sent) refuse('HEAD has no pull request: run send')
  const sha = sent.pr_head
  writeJson(path.join(dir, RUNNING), { pid: process.pid, tree: treeOf(root, sha) })
  try {
    const holds = () => treeOf(root, head(root)) === treeOf(root, sha) && !dirty(root).length
    const here = holds()
    const ran = launch(here ? root : treeAt(root, cfg, sha, '-mac-paths'), cfg, cfg.commands.macPaths)
    if (here && !holds()) return { status: 1, text: `${MAC_PATHS} at ${sha.slice(0, 12)}: nothing recorded: the checkout changed while it ran`, story, fields: { commit: sha } }
    const ok = ran.status === 0
    const tail = `${ran.stdout}\n${ran.stderr}`.trim().split('\n').slice(-15)
    writeJson(recordFile(dir, MAC_PATHS, root, sha), { commit: sha, tree: treeOf(root, sha), story, ok, exit: ran.status, tail, at: now() })
    return { status: ok ? 0 : 1, text: `${MAC_PATHS} at ${sha.slice(0, 12)}: ${ok ? 'passed' : `failed: ${tail.at(-1)}`}`, story, fields: { commit: sha, ok } }
  } finally {
    fs.rmSync(path.join(dir, RUNNING), { force: true })
  }
}

// A finding as a result and the list to answer say it.
const findingText = (f) => `${f.id} (${f.severity}) ${f.title} at ${f.where}${f.picture ? `, seen in ${f.picture}` : ''}: ${f.why.replace(/\n/g, '\n    ')}`

export const send = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const said = readBrief(dir)
  const poll = (cfg.ci?.poll || 15) * 1000
  const bound = (cfg.ci?.timeout || 3000) * 1000
  const deadline = Date.now() + bound
  const reviewsOf = () => reviewRecords(root, cfg, story).flatMap((r) => r.reviews || [])
  // Each result is said once: a reviewer whose findings were all answered was read, and one that found nothing is noted
  // as said when it is.
  const SAID = path.join(dir, 'said.json')
  const quiet = readJson(SAID, [])
  const told = new Set(reviewsOf().filter((v) => (v.findings || []).length ? v.findings.every((f) => f.answer) : quiet.includes(v.agent)).map((v) => v.agent))
  const say = (key, text) => {
    if (told.has(key)) return
    told.add(key)
    process.stdout.write(`${text}\n`)
  }
  // An inner step's event, as loop.mjs writes one of the step run alone.
  const noted = (step, at, status, fields) => event(root, cfg, story, step, { at, end: now(), exit: status, ...fields })
  const inner = async (step, work) => {
    const at = now()
    const out = await work()
    noted(step, at, out.status || 0, out.fields)
    return out
  }

  // The steps started beside CI, each a loop step in a process of its own that outlives this one, what it prints kept in
  // the records.
  const started = new Map()
  const start = (name, args) => {
    const log = path.join(dir, `send-${name}.log`)
    const fd = fs.openSync(log, 'w')
    const child = spawn(process.execPath, [path.join(HERE, 'loop.mjs'), ...args], { cwd: root, env: process.env, detached: true, stdio: ['ignore', fd, fd] })
    fs.closeSync(fd)
    const it = { over: false, status: null, log }
    it.ended = new Promise((resolve) => {
      const end = (status) => resolve(Object.assign(it, { over: true, status }))
      child.on('close', end)
      child.on('error', () => end(3))
    })
    child.unref()
    started.set(name, it)
  }
  const running = (name) => started.has(name) && !started.get(name).over
  const macRuns = () => {
    const { pid } = readJson(path.join(dir, RUNNING), {})
    return Boolean(pid) && alive(pid)
  }

  let since = Date.now()
  let unseen = 0
  let looked = 0
  let alone = null
  let round = null
  if (cfg.ci) fetchBase(root, cfg)
  for (;;) {
    forget()
    const tip = head(root)
    if (round && round !== tip) return { status: 1, text: `HEAD moved to ${tip.slice(0, 12)} while ${round.slice(0, 12)} was being read: gate it, then send again, which takes up what still runs`, story }
    const s = state(root, cfg, story)
    const sent = sentAt(dir, tip)
    if (!sent && ['review', 'push'].includes(s.step)) {
      const out = await inner('push', push)
      say(`push ${tip}`, out.text)
      if (out.status) return { status: out.status, text: '', story, fields: { commit: tip } }
      since = Date.now()
      looked = 0
      continue
    }
    const waited = s.step === 'review-tests'
    if (!sent && !waited) {
      const done = s.step === 'report' || s.step === 'done'
      return { status: done ? 0 : 1, text: done ? '' : `nothing is sent: the next step is ${s.step}: ${s.why}`, story, fields: { commit: tip } }
    }
    if (sent) round = tip

    // Every reviewer owed that neither runs nor was started by this command. The closing one is given what CI's first run
    // measured, so its first read waits for that run's end.
    const verdict = sent && cfg.ci ? ciAt(dir, sent) : null
    const answered = !sent || !cfg.ci || Boolean(verdict && (verdict.ok !== null || verdict.update))
    const reads = reviewing(dir)
    const due = (s.kinds || []).filter((k) => !reads.includes(k) && !started.has(k) && (k !== 'closing' || answered || fs.existsSync(path.join(dir, CI_FIRST))))
    for (const kind of due) start(kind, ['review', 'run', kind])
    const macDue = Boolean(sent) && macPathsDue(cfg, said)
    const macKey = sent && `${MAC_PATHS} ${sent.pr_head.slice(0, 12)}`
    const mac = () => (macDue ? recordAt(dir, MAC_PATHS, root, sent.pr_head) : null)
    if (macDue && !mac() && !macRuns() && !started.has(macKey)) start(macKey, ['mac-paths'])

    // One look at CI, every ci.poll seconds, while it has not answered.
    if (!answered && Date.now() - looked >= poll) {
      looked = Date.now()
      try {
        const { data } = await ci([], { since })
        unseen = 0
        for (const r of data?.runs || []) for (const j of r.jobs) if (j.failed) say(`job ${r.databaseId} ${r.attempt} ${j.name}`, `CI: ${jobText(j)}`)
        // What keeps the verdict open beside a run still going, which may ask for a person: a job no runner took twice.
        if (data?.open && !/^still running/.test(data.open)) say(`open ${data.open}`, `CI: ${data.open.replace(/(: |, then )run ci again$/, '')}`)
        if (data && (data.ok !== null || data.update)) {
          say(`ci ${data.checked} ${data.ok}`, `CI ${data.ok ? 'passed' : data.ok === false ? 'failed' : 'failed as its base did'} at ${String(data.checked).slice(0, 12)}`)
          noted('ci', alone || now(), data.ok === false ? 1 : 0, { commit: tip, ok: data.ok, running: false, alone: true })
          continue
        }
      } catch (e) {
        // GitHub not answering once is no verdict; three looks in a row are the loop's fault to say.
        if (!(e instanceof Stop) || e.status !== 3 || ++unseen >= 3) throw e
      }
    }

    // What came: each reviewer's findings, a reviewer that gave none, and what of `--nix` runs here.
    for (const v of reviewsOf()) {
      if (!v.findings.length && !told.has(v.agent)) writeJson(SAID, [...readJson(SAID, []), v.agent])
      say(v.agent, [`the ${v.kind} reviewer found ${v.findings.length || 'nothing'}${v.findings.length ? ':' : ''}`, ...v.findings.map((f) => `  ${findingText(f)}`)].join('\n'))
    }
    if (mac()) say(macKey, `${MAC_PATHS} at ${sent.pr_head.slice(0, 12)}: ${mac().ok ? 'passed' : `failed: ${mac().tail.at(-1)}`}`)
    const unanswered = []
    for (const [name, it] of started) {
      if (!it.over || it.status === 0) continue
      const kept = name.startsWith(MAC_PATHS) ? recordAt(dir, MAC_PATHS, root, sent?.pr_head) : (s.kinds || []).includes(name) ? null : true
      if (kept) continue
      const why = fs.readFileSync(it.log, 'utf8').trim()
      const one = name.startsWith(MAC_PATHS) ? name : `the ${name} reviewer`
      say(`no answer ${name}`, `${one} gave no answer:\n${why}`)
      unanswered.push(`${one} gave no answer: ${why.split('\n').slice(0, 3).join(' ')}: send starts it again`)
    }

    const waiting = [
      ...new Set([...reviewing(dir), ...[...started.keys()].filter((k) => running(k) && !k.startsWith(MAC_PATHS))]),
    ].map((k) => `the ${k} reviewer`)
    if (macDue && !mac() && (macRuns() || running(macKey))) waiting.push(MAC_PATHS)
    if (waiting.length || answered) alone = null
    else alone ||= now()
    if (!answered) waiting.push('CI')
    if (!waiting.length) {
      forget()
      const after = state(root, cfg, story)
      const next = (after.kinds || []).filter((k) => !started.has(k))
      if (after.step === 'land') {
        const out = await inner('land', land)
        if (out.status || out.data?.merge) return { ...out, status: out.status || 0 }
        // GitHub rebased it onto a base that moved: its new head is followed as the first was.
        say(`rebased ${out.fields?.updated}`, out.text)
        since = Date.now()
        looked = 0
        continue
      }
      if (['review', 'review-tests'].includes(after.step) && next.length && !unanswered.length) continue
      const open = reviewsOf().flatMap((v) => v.findings || []).filter((f) => !f.answer)
      const list = [...open.map(findingText), ...(after.failed || []), ...unanswered]
      return {
        status: 1,
        text: list.length ? `to answer, one list:\n${list.map((l) => `  - ${l}`).join('\n')}` : `the next step is ${after.step}: ${after.why}`,
        story,
        fields: { commit: tip, open: open.length },
      }
    }
    const left = deadline - Date.now()
    if (left <= 0) {
      if (alone) noted('ci', alone, 0, { commit: tip, ok: null, running: true, alone: true })
      return { status: 0, text: `not answered after ${Math.round(bound / 60000)} minutes: ${waiting.join(', ')}: send again, which takes the round up where it is`, story, fields: { commit: tip, waiting } }
    }
    let timer
    const tick = new Promise((resolve) => (timer = setTimeout(resolve, Math.min(left, poll))))
    await Promise.race([tick, ...[...started.values()].filter((x) => !x.over).map((x) => x.ended)])
    clearTimeout(timer)
  }
}
