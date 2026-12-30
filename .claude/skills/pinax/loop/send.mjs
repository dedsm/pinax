// send.mjs: the one command that takes a gated change to main (D-069). It sends HEAD to the change's pull request as a
// draft, starts every reviewer the change calls, what of `--nix` runs here and the runs of the browser's tests it changes, each a process of its own beside CI, says
// each result as it comes, and ends once every reviewer has answered and a finding is open, CI going on, or once all have
// answered: with one list to answer when anything came back, or with the change merged when nothing did, whichever answered
// last. Before the fixes replace a head whose run goes on, what that run answered is taken up. At the config's ci.timeout it ends naming what has not
// answered, and the same command takes the round up again: a reviewer goes on after it, and none is started twice.
//
// Once it has merged the change it writes the run's report.
//
// It decides nothing: what is owed is the state's (review-state.mjs), read again at every look, and each step is the one the loop
// runs alone (review run, push, ci, land), its record and its event the same.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { MAC_PATHS, TAKEN_UP, answersAt, ciAt, failedJobs, jobText, macPathsDue, notedOf, openOf, reviewRecords, sentAt, state } from './review-state.mjs'
import { treeAt } from './design.mjs'
import { ci } from './ci.mjs'
import { land } from './land.mjs'
import { roundsOf } from './pull-request.mjs'
import { push } from './push.mjs'
import { CI_FIRST } from './review-brief.mjs'
import { ranAtGate } from './test-reports.mjs'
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
  run,
  top,
  treeOf,
  writeJson,
} from './lib.mjs'
import { REPEAT, repeatRuns, repeatSaid, repeatsAt } from './now-and-then.mjs'

// The note of a run going on, a file for each tree: one still going on an older head is no run of the newer one's.
const NOTE = /^running-mac-paths-([0-9a-f]{40})\.json$/
const noteOf = (tree) => `running-mac-paths-${tree}.json`
const macRunning = (dir) =>
  fs.readdirSync(dir).map((n) => NOTE.exec(n)?.[1]).filter(Boolean).filter((tree) => {
    const { pid } = readJson(path.join(dir, noteOf(tree)), {})
    return Boolean(pid) && alive(pid)
  })

// What of a done check's `--nix` CI does not run, on the head the pull request holds: in the checkout when that is its
// tree, clean, and no older head's run reads it, else in a clone of its own, a tree's alone and gone once it ran. Kept by the head's tree, and only when what it read was that tree to its end.
export const macPaths = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const sent = sentAt(dir, head(root))
  if (!sent) refuse('HEAD has no pull request: run send')
  const sha = sent.pr_head
  const note = path.join(dir, noteOf(treeOf(root, sha)))
  const apart = macRunning(dir).length > 0
  writeJson(note, { pid: process.pid })
  let clone = null
  try {
    // Asked of git each time: the run is no write of the loop's, so what git said before it is still kept.
    const holds = () => {
      forget()
      return treeOf(root, head(root)) === treeOf(root, sha) && !dirty(root).length
    }
    const here = !apart && holds()
    if (!here) clone = treeAt(root, cfg, sha, { name: `-mac-paths-${treeOf(root, sha).slice(0, 12)}` })
    const ran = launch(clone || root, cfg, cfg.commands.macPaths)
    if (here && !holds()) return { status: 1, text: `${MAC_PATHS} at ${sha.slice(0, 12)}: nothing recorded: the checkout changed while it ran`, story, fields: { commit: sha } }
    const ok = ran.status === 0
    const tail = `${ran.stdout}\n${ran.stderr}`.trim().split('\n').slice(-15)
    writeJson(recordFile(dir, MAC_PATHS, root, sha), { commit: sha, tree: treeOf(root, sha), story, ok, exit: ran.status, tail, at: now() })
    return { status: ok ? 0 : 1, text: `${MAC_PATHS} at ${sha.slice(0, 12)}: ${ok ? 'passed' : `failed: ${tail.at(-1)}`}`, story, fields: { commit: sha, ok } }
  } finally {
    fs.rmSync(note, { force: true })
    if (clone) fs.rmSync(clone, { recursive: true, force: true })
  }
}

// A finding as a result and the list to answer say it.
const findingText = (f) => `${f.id} (${f.severity}) ${f.title} at ${f.where}${f.picture ? `, seen in ${f.picture}` : ''}: ${f.why.replace(/\n/g, '\n    ')}`

// A step started beside the reviewers that is none of them.
const isBeside = (name) => name.startsWith(MAC_PATHS) || name.startsWith(REPEAT)

// Why a step it started gave no answer, in a line of the list: from the words the step ends with, since a reviewer who looks
// at the screens says before them how the drawing goes. Of a long reason its first line and its last two, which a program
// that failed says why in; the whole is said as it comes.
const reasonOf = (log, story) => {
  const lines = log.split(`\n${story}: `)[0].split('\n').filter((l) => l.trim() && !/^\s+at /.test(l))
  const own = lines.slice(Math.max(0, lines.findIndex((l) => /^(?:loop \S+: |\S+ reviewer\b)/.test(l))))
  return (own.length > 3 ? [own[0], ...own.slice(-2)] : own).map((l) => l.trim()).join(' ')
}

// The report of a change that landed, written by the loop as the base holds it now, in a process of its own: a story that
// changes the loop is measured by what it landed. While it is written and shared the records say so (`reporting`): the
// session waits idle meanwhile, and drive/watch closes none that does. One that could not be written undoes no landing: `next` names it.
const reported = (root, cfg, story) => {
  const { LOOP_RUNNING: _r, LOOP_SOURCE: _s, LOOP_COMMIT: _c, ...env } = process.env
  const reporting = path.join(recordsOf(root, cfg, story), 'reporting')
  fs.writeFileSync(reporting, '')
  const done = run([process.execPath, path.join(root, cfg.home, 'loop.mjs'), 'report', '--status', 'landed', '--story', story], { cwd: root, env })
  fs.rmSync(reporting, { force: true })
  if (done.status !== 0) return `the report was not written: ${(done.stderr || done.stdout || done.error || '').trim()}`
  // What is next is said once, by this step.
  return done.stdout.split(`\n${story}: `)[0].trimEnd()
}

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
  // Each result is said once: a reviewer whose findings were all answered was read, and one that found nothing that waits for
  // an answer is noted as said when it is. So is each failed job, by its run and attempt: one said is not said again before the fixes go.
  const SAID = path.join(dir, 'said.json')
  const quiet = readJson(SAID, [])
  const keep = (key) => {
    const kept = readJson(SAID, [])
    if (!kept.includes(key)) writeJson(SAID, [...kept, key])
  }
  const jobKey = (r, j) => `job ${r.databaseId} ${r.attempt} ${j.name}`
  const answers = (v) => v.findings.every((f) => f.answer || (v.kind === 'closing' && f.severity === 'low'))
  const told = new Set(reviewsOf().filter((v) => quiet.includes(v.agent) || (answers(v) && v.findings.some((f) => f.answer))).map((v) => v.agent))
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

  // What the older head's run answered before the fixes replace it: its failed jobs neither said yet nor run again by the
  // fixes' gate, each now said. Nothing where that run gave its verdict, whose failures were a list to answer. GitHub not
  // answering holds no fix back: the new head's run answers for it.
  const takenUp = async (tip) => {
    const pushed = readJson(path.join(dir, 'push.json'))
    if (!cfg.ci || !pushed?.pr || pushed.pending) return []
    const last = ciAt(dir, pushed)
    if (last && last.ok !== null) return []
    const at = now()
    let data = null
    try {
      data = (await ci([], { since: Date.parse(pushed.at), older: true })).data
    } catch (e) {
      if (!(e instanceof Stop) || e.status !== 3) throw e
    }
    if (!data) return []
    if (data.ok !== null) noted('ci', at, data.ok ? 0 : 1, { commit: pushed.head, ok: data.ok, running: false, alone: true })
    const said = readJson(SAID, [])
    const jobs = data.runs.flatMap((r) => failedJobs({ runs: [r] }).filter((j) => !said.includes(jobKey(r, j))).map((j) => [jobKey(r, j), j]))
    for (const [key] of jobs) keep(key)
    return jobs.filter(([, j]) => !ranAtGate(root, dir, tip, j)).map(([, j]) => `CI at ${String(pushed.pr_head).slice(0, 12)}: ${jobText(j)}`)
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

  let since = Date.now()
  let unseen = 0
  let looked = 0
  let alone = null
  let round = null
  let asked = false
  if (cfg.ci) fetchBase(root, cfg)
  for (;;) {
    forget()
    const tip = head(root)
    if (round && round !== tip) return { status: 1, text: `HEAD moved to ${tip.slice(0, 12)} while ${round.slice(0, 12)} was being read: gate it, then send again, which takes up what still runs`, story }
    const s = state(root, cfg, story)
    const sent = sentAt(dir, tip)
    if (!sent && ['review', 'push'].includes(s.step)) {
      const missed = await takenUp(tip)
      if (missed.length) {
        writeJson(path.join(dir, TAKEN_UP), { head: tip, jobs: missed })
        return {
          status: 1,
          text: `nothing is pushed: CI answered this of the head the pull request holds, which the gate of the fixes has not run again. Fix each in a commit, gate and send, or send again to push HEAD as it is\nto answer, one list:\n${missed.map((l) => `  - ${l}`).join('\n')}`,
          story,
          fields: { commit: tip, open: 0 },
        }
      }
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
      return { status: done ? 0 : 1, text: s.step === 'report' ? reported(root, cfg, story) : done ? '' : `nothing is sent: the next step is ${s.step}: ${s.why}`, story, fields: { commit: tip } }
    }
    if (sent) round = tip

    // Every reviewer owed that neither runs nor was started by this command. The closing one is given what CI's first run
    // measured: while no fix was sent, its first read waits for that run's end, and for no rehearsal of a release beside it; beside
    // the fixes' own run it waits for none.
    const verdict = sent && cfg.ci ? ciAt(dir, sent) : null
    // A red run may have been asked for again by hand since it was read, so the first look of a command goes to it too.
    const answered = !sent || !cfg.ci || Boolean(verdict && (verdict.ok || verdict.update || (verdict.ok === false && asked)))
    const measured = Boolean(sent) && readJson(path.join(dir, CI_FIRST))?.ended === true
    const reads = reviewing(dir)
    const due = (s.kinds || []).filter((k) => !reads.includes(k) && !started.has(k) && (k !== 'closing' || answered || measured || roundsOf(dir).length > 1))
    for (const kind of due) start(kind, ['review', 'run', kind])
    const macDue = Boolean(sent) && macPathsDue(cfg, said)
    const macRuns = () => macRunning(dir).includes(treeOf(root, sent.pr_head))
    const macKey = sent && `${MAC_PATHS} ${sent.pr_head.slice(0, 12)}`
    const mac = () => (macDue ? recordAt(dir, MAC_PATHS, root, sent.pr_head) : null)
    if (macDue && !mac() && !macRuns() && !started.has(macKey)) start(macKey, ['mac-paths'])
    const repeats = () => (sent ? repeatsAt(root, cfg, dir, story, tip).owed.length > 0 : false)
    const repeatKey = `${REPEAT} ${tip.slice(0, 12)}`
    if (repeats() && !repeatRuns(dir) && !started.has(repeatKey)) start(repeatKey, [REPEAT])

    // One look at CI, every ci.poll seconds, while it has not answered.
    if (!answered && Date.now() - looked >= poll) {
      looked = Date.now()
      asked = true
      try {
        const { data } = await ci([], { since })
        unseen = 0
        for (const r of data?.runs || []) {
          for (const j of r.jobs.filter((x) => x.failed)) {
            say(jobKey(r, j), `CI: ${jobText(j)}`)
            keep(jobKey(r, j))
          }
        }
        // What keeps the verdict open beside a run still going, which may ask for a person: a job that never ran, twice.
        if (data?.open && !/^still running/.test(data.open)) say(`open ${data.open}`, `CI: ${data.open.replace(/(: |, then )run ci again$/, '')}`)
        if (data && (data.ok !== null || data.update)) {
          if (verdict?.ok === data.ok) continue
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
      if (answers(v)) keep(v.agent)
      say(v.agent, [`the ${v.kind} reviewer found ${v.findings.length || 'nothing'}${v.findings.length ? ':' : ''}`, ...v.findings.map((f) => `  ${findingText(f)}`)].join('\n'))
    }
    if (mac()) say(macKey, `${MAC_PATHS} at ${sent.pr_head.slice(0, 12)}: ${mac().ok ? 'passed' : `failed: ${mac().tail.at(-1)}`}`)
    const ran = sent && repeatSaid(root, dir, tip)
    if (ran) say(repeatKey, ran)
    const unanswered = []
    for (const [name, it] of started) {
      if (!it.over || it.status === 0) continue
      const beside = isBeside(name)
      const kept = name.startsWith(MAC_PATHS) ? recordAt(dir, MAC_PATHS, root, sent?.pr_head) : name.startsWith(REPEAT) ? name !== repeatKey || !repeats() : (s.kinds || []).includes(name) ? null : true
      if (kept) continue
      const why = fs.readFileSync(it.log, 'utf8').trim()
      const one = beside ? name : `the ${name} reviewer`
      say(`no answer ${name}`, `${one} gave no answer:\n${why}`)
      unanswered.push(`${one} gave no answer: ${reasonOf(why, story)}: send starts it again`)
    }

    const waiting = [
      ...new Set([...reviewing(dir), ...[...started.keys()].filter((k) => running(k) && !isBeside(k))]),
    ].map((k) => `the ${k} reviewer`)
    // The tests are run in the checkout, so nothing of it is mended before they have ended.
    if (repeatRuns(dir) || running(repeatKey)) waiting.push('the tests of the browser it changes')
    // A finding open and nobody left to read: the round is over, whatever still runs, since the fixes' push starts it again.
    const over = Boolean(sent) && !waiting.length && openOf(reviewRecords(root, cfg, story)).length > 0
    if (macDue && !mac() && (macRuns() || running(macKey))) waiting.push(MAC_PATHS)
    if (waiting.length || answered) alone = null
    else alone ||= now()
    // A run that never ran twice waits for a person, not for GitHub.
    const stuck = asked && sent && cfg.ci ? ciAt(dir, sent)?.stuck : null
    if (!answered && !stuck) waiting.push('CI')
    if (over || !waiting.length) {
      forget()
      const after = state(root, cfg, story)
      const next = (after.kinds || []).filter((k) => !started.has(k))
      if (after.step === 'land') {
        const out = await inner('land', land)
        if (out.data?.merge) return { ...out, status: 0, text: `${out.text}\n${reported(root, cfg, story)}` }
        if (out.status) return out
        // GitHub rebased it onto a base that moved: its new head is followed as the first was.
        say(`rebased ${out.fields?.updated}`, out.text)
        since = Date.now()
        looked = 0
        continue
      }
      if (['review', 'review-tests'].includes(after.step) && next.length && !unanswered.length && !stuck) continue
      const records = reviewRecords(root, cfg, story)
      const open = openOf(records)
      // Beside a finding that is answered, one noted may be fixed in the same round.
      const noted = open.length ? notedOf(records).map((f) => `${findingText(f)} (noted: fixed in this round or left as it is)`) : []
      const { failed, sofar } = answersAt(root, cfg, dir, story, tip, said)
      const list = [...open.map(findingText), ...noted, ...failed, ...sofar, ...(stuck ? [`CI at ${sent.pr_head.slice(0, 12)}: ${stuck}`] : []), ...unanswered]
      const runsOn = over && waiting.length ? `${waiting.join(' and ')} still ${waiting.length > 1 ? 'run' : 'runs'} at ${sent.pr_head.slice(0, 12)}, and nothing waits for it: send takes up what CI answered before it pushes the fixes\n` : ''
      return {
        status: 1,
        text: list.length ? `${runsOn}to answer, one list:\n${list.map((l) => `  - ${l}`).join('\n')}` : `the next step is ${after.step}: ${after.why}`,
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
