// The harness's stand-in for Claude Code's non-interactive mode (`claude -p`), which the loop starts each reviewer and
// the retro's proposer through (not a test file itself); beside harness.mjs, which plants it first on every world's
// PATH. Each run is logged a JSON line in $FAKE_DIR/claude-calls.jsonl (its argv, its folder, its start and end, the
// variables it was given, those of its prompt cache apart), writes its transcript where Claude Code writes a session's ($CLAUDE_CONFIG_DIR/projects/<the
// folder, every character but a letter or a digit made ->/<--session-id>.jsonl), and prints the one JSON result
// `--output-format json` prints. What it answers is the next of $FAKE_DIR/answers/<kind>.json (a list, each
// `{ "output": … }` its structured output, `effort` beside it the one it ran at where that is not the one asked, `{ "fail": "<why>" }` a run that fails, `{ "none": true }` a run that ends
// with no structured output), the kind read from the brief its prompt names (`review-brief-<kind>-…`, else `retro`);
// with none left, an empty review (a general reviewer's with the harness's re-rating). Given $FAKE_DIR/barrier (the
// kinds, one a line), each run waits up to 5 s for every kind it names to have started, and notes `alone-<kind>` when
// one never did: runs started one after another are told from runs side by side. `noted` in the log is what the loop noted
// of the review that runs (its reviewing note), as each run found it.
import fs from 'node:fs'
import path from 'node:path'

export const FAKE_CLAUDE = `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const dir = process.env.FAKE_DIR
const argv = process.argv.slice(2)
const opt = (name) => { const i = argv.indexOf(name); return i < 0 ? null : argv[i + 1] }
const prompt = opt('-p') || ''
const kind = (/review-brief-(\\w+)-[0-9a-f]{12}\\.md/.exec(prompt) || [])[1] || 'retro'
const at = new Date().toISOString()
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)
fs.writeFileSync(path.join(dir, 'began-' + kind), at)
fs.appendFileSync(path.join(dir, 'began'), kind + '\\n')
// Held until the test's file hold-<kind> is gone, 20 s at most: a reviewer that still reads.
for (let held = 0; fs.existsSync(path.join(dir, 'hold-' + kind)) && held < 20000; held += 50) sleep(50)
const barrier = path.join(dir, 'barrier')
if (fs.existsSync(barrier)) {
  fs.writeFileSync(path.join(dir, 'started-' + kind), at)
  const all = fs.readFileSync(barrier, 'utf8').split('\\n').filter(Boolean)
  let waited = 0
  while (!all.every((k) => fs.existsSync(path.join(dir, 'started-' + k))) && waited < 5000) { sleep(20); waited += 20 }
  if (!all.every((k) => fs.existsSync(path.join(dir, 'started-' + k)))) fs.writeFileSync(path.join(dir, 'alone-' + kind), at)
}
// Another run's note may be half written, or gone since it was listed: a run that failed on it would be started again, its answer spent.
const noteAt = (file) => { try { return [JSON.parse(fs.readFileSync(file, 'utf8'))] } catch { return [] } }
const answers = path.join(dir, 'answers', kind + '.json')
const count = path.join(dir, 'answers', kind + '.n')
const list = fs.existsSync(answers) ? JSON.parse(fs.readFileSync(answers, 'utf8')) : []
const n = fs.existsSync(count) ? Number(fs.readFileSync(count, 'utf8')) : 0
fs.mkdirSync(path.join(dir, 'answers'), { recursive: true })
fs.writeFileSync(count, String(n + 1))
const RERATING = { size: 'S', size_reason: 'one function in one crate, as predicted', risk: 'low', risk_reason: 'nothing it changes is relied on yet', own: [] }
const answer = list[n] || { output: { findings: [], ...(kind === 'general' ? RERATING : {}) } }
const session = opt('--session-id') || 'no-session'
const model = { opus: 'claude-opus-5-5', sonnet: 'claude-sonnet-5-5' }[opt('--model')] || opt('--model')
const usage = { input_tokens: 100, output_tokens: 20, cache_read_input_tokens: 1000, cache_creation_input_tokens: 0 }
const project = path.join(process.env.CLAUDE_CONFIG_DIR, 'projects', process.cwd().replace(/[^A-Za-z0-9]/g, '-'))
fs.mkdirSync(project, { recursive: true })
const lines = [
  { type: 'user', timestamp: at, sessionId: session, message: { role: 'user', content: prompt } },
  { type: 'assistant', timestamp: at, sessionId: session, effort: answer.effort || opt('--effort'), message: { id: 'm-' + session, role: 'assistant', model, content: [{ type: 'text', text: 'Read.' }], usage } },
]
fs.writeFileSync(path.join(project, session + '.jsonl'), lines.map((l) => JSON.stringify(l)).join('\\n') + '\\n')
fs.appendFileSync(path.join(dir, 'claude-calls.jsonl'), JSON.stringify({ argv, cwd: process.cwd(), kind, at, noted: fs.globSync(path.join(process.cwd(), 'tmp/loop/*/reviewing*.json')).flatMap(noteAt)[0] || null, end: new Date().toISOString(), env: { SKIP_PINAX_HOOK: process.env.SKIP_PINAX_HOOK || null, SKIP_BRAIN_HOOK: process.env.SKIP_BRAIN_HOOK || null, CLAUDECODE: process.env.CLAUDECODE || null }, cache: Object.fromEntries(Object.entries(process.env).filter(([k]) => /PROMPT_CACH/.test(k))) }) + '\\n')
const result = { type: 'result', subtype: 'success', is_error: false, session_id: session, num_turns: 2, duration_ms: 10, total_cost_usd: 0.25, usage, modelUsage: { [model]: { inputTokens: 100, outputTokens: 20, costUSD: 0.25 } } }
if (answer.fail) {
  process.stdout.write(JSON.stringify({ ...result, subtype: 'error_during_execution', is_error: true, result: answer.fail }) + '\\n')
  process.exit(1)
}
if (answer.none) {
  process.stdout.write(JSON.stringify({ ...result, subtype: 'error_max_structured_output_retries', is_error: true, result: 'no structured output' }) + '\\n')
  process.exit(0)
}
process.stdout.write(JSON.stringify({ ...result, result: 'done', structured_output: answer.output }) + '\\n')
`
// The calls the stand-in logged, in the order they ended.
export const claudeCalls = (fakeDir) => {
  const file = path.join(fakeDir, 'claude-calls.jsonl')
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)) : []
}
// The next runs of a kind answer these, in order.
export const answering = (fakeDir, kind, list) => {
  fs.mkdirSync(path.join(fakeDir, 'answers'), { recursive: true })
  fs.writeFileSync(path.join(fakeDir, 'answers', `${kind}.json`), JSON.stringify(list))
  fs.rmSync(path.join(fakeDir, 'answers', `${kind}.n`), { force: true })
}
