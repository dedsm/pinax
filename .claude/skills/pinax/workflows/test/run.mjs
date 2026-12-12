// The workflows' offline tests: `node <workflows>/test/run.mjs [scenario…]`, plain node, no
// dependency. It runs feat.js, review.js and retro.js as the Workflow runtime would, with its hooks stubbed (agent,
// parallel, pipeline, phase, log, args, budget, workflow; Date.now, argless new Date and Math.random throw, as they do
// there), so no token goes to a broken loop. Each agent call is answered by its label from a scripted scenario, and
// each answer is checked against the call's schema; a relay (a call whose prompt starts run.sh) is not scripted: its
// start, poll and reads run for real, through the real run.sh, watch.sh and bin/ scripts, in a throwaway git checkout
// under the checkout's tmp/workflow-test/, with a fake dev script (config.mjs) in place of the project's commands.
// Every poll and every read is held to the ~2,000 characters a command-output filter keeps, and every call's model and
// effort to the roles config.mjs gives. Everything project-specific comes from config.mjs.
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import config from './config.mjs'

const here = path.dirname(fileURLToPath(import.meta.url))
const checkout = path.resolve(here, '..', config.workflowDir.split('/').map(() => '..').join('/'))
const base = path.join(checkout, 'tmp', 'workflow-test')
const CUT = 2000
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor

// git with no global or system config and a fixed identity, for the throwaway checkouts and every command run there.
const gitEnv = {
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Workflow Test',
  GIT_AUTHOR_EMAIL: 'workflow-test@example.invalid',
  GIT_COMMITTER_NAME: 'Workflow Test',
  GIT_COMMITTER_EMAIL: 'workflow-test@example.invalid',
}

// A command line run by bash, asynchronously: {code, out, err}.
const bash = (cmd, cwd, env) =>
  new Promise((resolve) => {
    const p = spawn('bash', ['-c', cmd], { cwd, env, stdio: ['ignore', 'pipe', 'pipe'] })
    let out = ''
    let err = ''
    p.stdout.on('data', (d) => (out += d))
    p.stderr.on('data', (d) => (err += d))
    p.on('close', (code) => resolve({ code, out, err }))
  })
const git = (cwd, ...a) => {
  const r = spawnSync('git', a, { cwd, env: { ...process.env, ...gitEnv }, encoding: 'utf8' })
  if (r.status !== 0) throw new Error(`git ${a.join(' ')}: ${r.stderr}`)
  return r.stdout
}

// A JSON schema check, as far as the workflows' schemas go: type (or types), properties, required, items, enum.
const typeOf = (v) => (v === null ? 'null' : Array.isArray(v) ? 'array' : Number.isInteger(v) ? 'integer' : typeof v)
const validate = (schema, v, at = '$') => {
  const types = [].concat(schema.type || [])
  const t = typeOf(v)
  if (types.length && !types.includes(t) && !(t === 'integer' && types.includes('number'))) return [`${at}: ${t}, not ${types.join('|')}`]
  if (schema.enum && !schema.enum.includes(v)) return [`${at}: ${JSON.stringify(v)} not in ${JSON.stringify(schema.enum)}`]
  const errs = []
  if (t === 'object' && schema.properties) {
    for (const k of schema.required || []) if (!(k in v)) errs.push(`${at}.${k}: missing`)
    for (const [k, s] of Object.entries(schema.properties)) if (k in v) errs.push(...validate(s, v[k], `${at}.${k}`))
  }
  if (t === 'array' && schema.items) v.forEach((x, i) => errs.push(...validate(schema.items, x, `${at}[${i}]`)))
  return errs
}
// The runtime refuses a schema whose root is no object or whose required names a property it lacks.
const wellFormed = (schema, at = '$') => {
  const errs = []
  if (schema.type === 'object' && schema.properties) {
    for (const k of schema.required || []) if (!(k in schema.properties)) errs.push(`${at}: required ${k} is no property`)
    for (const [k, s] of Object.entries(schema.properties)) errs.push(...wellFormed(s, `${at}.${k}`))
  }
  if (schema.items) errs.push(...wellFormed(schema.items, `${at}[]`))
  return errs
}

// The Workflow runtime's refusals of a clock and of randomness.
const RealDate = Date
function FakeDate(...a) {
  if (!a.length) throw new Error('new Date() with no argument is refused in a workflow')
  return new RealDate(...a)
}
FakeDate.now = () => {
  throw new Error('Date.now() is refused in a workflow')
}
FakeDate.parse = RealDate.parse
FakeDate.UTC = RealDate.UTC
const FakeMath = Object.create(Math, {
  random: {
    value: () => {
      throw new Error('Math.random() is refused in a workflow')
    },
  },
})

// One scenario's world: a throwaway checkout, the agent calls made, the relays run, and the checks failed.
class World {
  constructor(name, scenario) {
    this.name = name
    this.scenario = scenario
    this.dir = path.join(base, name)
    this.repo = path.join(this.dir, 'repo')
    this.calls = []
    this.relays = []
    this.problems = []
    this.counts = {}
    this.clock = 0
    this.env = { ...process.env, ...gitEnv, ...(scenario.env || {}) }
  }
  make() {
    fs.rmSync(this.dir, { recursive: true, force: true })
    fs.mkdirSync(this.repo, { recursive: true })
    const from = path.join(checkout, config.workflowDir)
    fs.cpSync(from, path.join(this.repo, config.workflowDir), { recursive: true, filter: (p) => !p.startsWith(path.join(from, 'test')) })
    for (const [p, f] of Object.entries(config.files)) this.write(p, f.text, f.mode)
    git(this.repo, 'init', '-q', '-b', 'main')
    git(this.repo, 'add', '-A')
    git(this.repo, 'commit', '-q', '-m', 'start')
    fs.mkdirSync(path.join(this.repo, '.git', 'fake'), { recursive: true })
  }
  write(p, text, mode) {
    const f = path.join(this.repo, p)
    fs.mkdirSync(path.dirname(f), { recursive: true })
    fs.writeFileSync(f, text)
    if (mode) fs.chmodSync(f, mode)
  }
  read(p) {
    return fs.readFileSync(path.join(this.repo, p), 'utf8')
  }
  exists(p) {
    return fs.existsSync(path.join(this.repo, p))
  }
  // A mode of the fake dev script: test (red, compile, pass) or check (pass, fail, huge, slow, hang-once).
  mode(command, value) {
    fs.writeFileSync(path.join(this.repo, '.git', 'fake', command), value)
  }
  // An agent's own stamp, later each time.
  stamp() {
    this.clock++
    return new RealDate(RealDate.UTC(2026, 11, 12, 10, 0, this.clock)).toISOString().replace(/\.\d+Z$/, 'Z')
  }
  stamped(o) {
    return { ...o, start: this.stamp(), end: this.stamp() }
  }
  problem(p) {
    this.problems.push(p)
  }
  labels() {
    return this.calls.map((c) => c.label)
  }

  // A relay, run for real: start, then poll until final, then each read, from the checkout, as an agent would.
  async relay(prompt, label) {
    const start = (prompt.match(/^(timeout -k \S+ \S+ \S*run\.sh start .*)$/m) || [])[1]
    const poll = (prompt.match(/`(timeout -k \S+ \S+ \S*run\.sh poll [^`]*)`/) || [])[1]
    const reads = [...prompt.matchAll(/^(\d+)\. (timeout -k \S+ \S+ \S*run\.sh tail .*)$/gm)].map((m) => ({ n: Number(m[1]), command: m[2] }))
    if (!start || !poll) throw new Error(`relay ${label}: no start or poll command in its prompt`)
    const record = { label, start, poll, polls: [], reads: [] }
    this.relays.push(record)
    const started = await bash(start, this.repo, this.env)
    record.started = started
    if (started.out.length + started.err.length > CUT) this.problem(`relay ${label}: start printed ${started.out.length} characters`)
    let result = null
    for (let i = 0; i < 400; i++) {
      const p = await bash(poll, this.repo, this.env)
      record.polls.push(p.out.length)
      if (p.out.length > CUT) this.problem(`relay ${label}: a poll printed ${p.out.length} characters, past ${CUT}`)
      try {
        result = JSON.parse(p.out)
      } catch {
        result = null
      }
      if (result && result.final === true) break
    }
    if (!result) throw new Error(`relay ${label}: no JSON from its poll`)
    const texts = []
    for (const x of reads) {
      const r = await bash(x.command, this.repo, this.env)
      const text = r.out + r.err
      record.reads.push(text.length)
      if (text.length > CUT) this.problem(`relay ${label}: read ${x.n} printed ${text.length} characters, past ${CUT}`)
      texts.push({ n: x.n, text })
    }
    return { ...result, reads: texts }
  }

  // The scripted answer to one call: a hook (scenario.relay[label] for a relay, applied to its real result) or an
  // answer (scenario.answers[label], or the first matching key of answers given as /regex/). A value that is an array
  // gives its items one per call; a function is called with the world, the prompt and the call's number.
  pick(table, label) {
    if (!table) return undefined
    if (label in table) return table[label]
    for (const [k, v] of Object.entries(table)) if (k.startsWith('/') && new RegExp(k.slice(1, k.lastIndexOf('/'))).test(label)) return v
    return undefined
  }
  async answer(entry, label, prompt, n, given) {
    let v = entry
    if (Array.isArray(v)) v = v[Math.min(n, v.length - 1)]
    if (typeof v === 'function') v = await v(this, prompt, n, given)
    return v
  }

  agentFor(script, risk) {
    return async (prompt, opts = {}) => {
      const label = opts.label || '(no label)'
      const n = (this.counts[`${script}:${label}`] = (this.counts[`${script}:${label}`] || 0) + 1) - 1
      const relay = /run\.sh start /.test(prompt)
      this.calls.push({ script, label, model: opts.model, effort: opts.effort, phase: opts.phase, relay, prompt })
      if (opts.schema) {
        const bad = wellFormed(opts.schema)
        if (bad.length) this.problem(`${script} ${label}: its schema is not well formed: ${bad.join('; ')}`)
      }
      const want = config.roleOf(script, label.replace(/-relay-\d+$/, ''), relay, risk())
      if (!want) this.problem(`${script} ${label}: no role in config for this call`)
      else if (want.model !== opts.model || want.effort !== opts.effort) {
        this.problem(`${script} ${label}: runs on ${opts.model}/${opts.effort}, not ${want.model}/${want.effort}`)
      }
      const before = this.pick(this.scenario.before, label)
      if (before) await this.answer(before, label, prompt, n)
      let v
      if (relay) {
        // A relay's hook is keyed by its run's label, every relay of that run counted: the first relay is call 0, the
        // relay that polls it again call 1, and so on. 'dead' stands for a relay that gave nothing (it died).
        const run = label.replace(/-relay-\d+$/, '')
        const k = (this.counts[`relay:${run}`] = (this.counts[`relay:${run}`] || 0) + 1) - 1
        const hook = this.pick(this.scenario.relay, run)
        const pickHook = Array.isArray(hook) ? hook[Math.min(k, hook.length - 1)] : hook
        v = pickHook === 'dead' ? null : await this.relay(prompt, label)
        if (typeof pickHook === 'function') v = await pickHook(this, prompt, k, v)
      } else {
        const entry = this.pick(this.scenario.answers, label) ?? this.pick(defaults, label)
        if (entry === undefined) throw new Error(`${script}: no scripted answer for agent ${label}`)
        v = await this.answer(entry, label, prompt, n)
      }
      if (v !== null && v !== undefined && opts.schema) {
        const errs = validate(opts.schema, v)
        if (errs.length) throw new Error(`${script} ${label}: the answer does not fit its schema: ${errs.slice(0, 5).join('; ')}`)
      }
      return v ?? null
    }
  }

  async run(script, args, risk = () => this.scenario.risk || 'medium', nested = false) {
    const file = path.join(this.repo, config.workflowDir, config.scripts[script])
    const src = fs.readFileSync(file, 'utf8').replace(/^export const meta = /m, 'const meta = ')
    const fn = new AsyncFunction('agent', 'parallel', 'pipeline', 'phase', 'log', 'args', 'budget', 'workflow', 'Date', 'Math', src)
    const parallel = async (thunks) => Promise.all(thunks.map((t) => Promise.resolve().then(t).catch(() => null)))
    const pipeline = async (items, ...stages) =>
      Promise.all(
        items.map(async (item, i) => {
          let v = item
          try {
            for (const s of stages) v = await s(v, item, i)
            return v
          } catch {
            return null
          }
        }),
      )
    const workflow = async (ref, a) => {
      if (nested) throw new Error('workflow() inside a child workflow')
      const name = Object.entries(config.scripts).find(([, f]) => ref.scriptPath && ref.scriptPath.endsWith(`/${f}`))
      if (!name) throw new Error(`workflow(): unknown script ${JSON.stringify(ref)}`)
      return this.run(name[0], a, risk, true)
    }
    const budget = { total: null, spent: () => 0, remaining: () => Infinity }
    return fn(this.agentFor(script, risk), parallel, pipeline, () => {}, () => {}, args, budget, workflow, FakeDate, FakeMath)
  }

  // feat's args for one epic of the throwaway checkout.
  featArgs(epic = {}) {
    const id = epic.id || 'E01'
    return {
      checkout: this.repo,
      runDir: path.join(this.repo, config.runDir(id)),
      story: path.join(this.repo, 'docs/story.md'),
      epic: { id, title: 'the epic under test', size: 'S', done_when: `\`${config.test([config.tests[0]])}\` passes`, files: [config.code, ...config.tests], ...epic },
      criteria: [{ label: 'AC1', tag: 'test', text: 'the answer is right' }],
      reviewScript: path.join(this.repo, config.workflowDir, config.scripts.review),
    }
  }
  async feat(epic) {
    const args = this.featArgs(epic)
    fs.mkdirSync(args.runDir, { recursive: true })
    return this.run('feat', args)
  }
}

// The answers every scenario shares unless it gives its own: a triage of size S and medium risk whose done check is the
// first test, a test author whose tests are red, an implementer that makes them pass, lenses that find nothing, and a
// causes agent that names a cause for every item.
const triage = (w, over = {}) =>
  w.stamped({
    size: 'S',
    files: [config.code, ...config.tests],
    missing: [],
    code_lines: 40,
    test_lines: 20,
    modules: ['src'],
    size_evidence: 'one module',
    risk: w.scenario.risk || 'medium',
    triggers: [],
    risk_evidence: 'small',
    done_check: { holds: true, why: 'the test proves it', commands: [config.test([config.tests[0]])] },
    ...over,
  })
const author = (w, tests = config.tests, commands = [config.test(tests)]) => {
  w.mode('test', 'red')
  for (const t of tests.filter((t) => !t.includes('{'))) w.write(t, `#[test]\nfn it() { assert_eq!(answer(), 42); }\n// ${w.name}\n`)
  return w.stamped({ tests, commands, criteria: [{ criterion: 'AC1', proven_by: tests[0] }], not_tested: [], stand_ins: [] })
}
const builds = (w, extra = {}) => {
  w.write(config.code, 'pub fn answer() -> u32 {\n    42\n}\n')
  w.mode('test', 'pass')
  return w.stamped({ summary: 'built it', files: [config.code], uncertainties: [], objections: [], ...extra })
}
const nothing = (w) => w.stamped({ findings: [] })
const defaults = {
  triage: (w) => triage(w),
  'test-author-1': (w) => author(w),
  '/^build-\\d+$/': (w) => builds(w),
  '/^lens:/': (w) => nothing(w),
  verify: (w, prompt) => w.stamped({ verdicts: [...prompt.matchAll(/"id": "(F\d+)"/g)].map((m) => ({ id: m[1], keep: true, evidence: 'it is real' })) }),
  causes: (w, prompt) => w.stamped({ causes: [...new Set([...prompt.matchAll(/"id": "(C\d+)"/g)].map((m) => m[1]))].map((id) => ({ id, cause: 'runner', evidence: 'the scenario said so' })) }),
}

const ok = (cond, what) => {
  if (!cond) throw new Error(what)
}
const eq = (a, b, what) => ok(JSON.stringify(a) === JSON.stringify(b), `${what}: ${JSON.stringify(a)}, not ${JSON.stringify(b)}`)
const relayOf = (w, label) => w.relays.filter((r) => r.label === label || r.label.startsWith(`${label}-relay-`))
const stale = (w) => {
  const found = []
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      if (!e.isDirectory()) continue
      if (/\.stale-\d+$/.test(e.name)) found.push(path.join(d, e.name))
      else walk(path.join(d, e.name))
    }
  }
  if (fs.existsSync(path.join(w.repo, 'tmp'))) walk(path.join(w.repo, 'tmp'))
  return found
}
const everyStepTimed = (result) => {
  ok(Array.isArray(result.timing) && result.timing.length, 'the result has no timing')
  for (const t of result.timing) ok(typeof t.model === 'string' && typeof t.effort === 'string', `timing step ${t.step} records no model or effort`)
}
// The literal object a source declares as `const <name> = {…}`, evaluated.
const literal = (src, name) => {
  const at = src.indexOf(`const ${name} = {`)
  if (at < 0) return undefined
  let i = src.indexOf('{', at)
  let depth = 0
  const from = i
  for (; i < src.length; i++) {
    if (src[i] === '{') depth++
    if (src[i] === '}' && --depth === 0) break
  }
  return new Function(`return (${src.slice(from, i + 1)})`)()
}

const scenarios = {
  // The model and the effort of every role, in the workflows' tables, are the ones config gives.
  roles: {
    async test() {
      const src = (s) => fs.readFileSync(path.join(checkout, config.workflowDir, config.scripts[s]), 'utf8')
      eq(literal(src('feat'), 'ROLES'), config.roles.feat, "feat's ROLES")
      const risks = literal(src('feat'), 'RISKS')
      eq(Object.fromEntries(Object.entries(risks).map(([k, v]) => [k, { model: v.model, effort: v.effort }])), config.roles.risks, "feat's RISKS")
      eq(literal(src('review'), 'ROLES'), config.roles.review, "review's ROLES")
      eq(literal(src('retro'), 'ROLES'), config.roles.retro, "retro's ROLES")
      eq(literal(src('review'), 'LENSES'), config.lenses, "review's LENSES")
    },
    noRepo: true,
  },

  // 1. The happy path: size M, medium risk with a trigger: done, reviewed with M's lenses and the risk's, every step
  // timed with its model and effort, the actual size measured.
  happy: {
    answers: {
      triage: (w) => triage(w, { size: 'M', triggers: [{ trigger: config.trigger, where: 'the workflows' }] }),
    },
    async test(w) {
      const r = await w.feat({ size: 'M' })
      eq(r.status, 'done', 'status')
      eq(r.reviews[0].lenses, [...config.lenses.M, ...config.riskLenses], "the review's lenses")
      eq(r.reviews[0].assessment, 'approve', "the review's assessment")
      everyStepTimed(r)
      ok(r.timing.some((t) => t.model === 'opus') && r.timing.some((t) => t.model === 'sonnet'), 'timing records both opus and sonnet steps')
      ok(r.size.actual && r.size.actual.code.files >= 1, `the actual size was measured: ${JSON.stringify(r.size.actual)}`)
      eq(r.attempts, 1, 'attempts')
      eq(r.knobs.roles, config.roles.feat, "the report's roles")
      ok(w.calls.find((c) => c.label === 'triage').prompt.includes(config.sizeRule), "the triage's prompt gives the size rules word for word")
      ok(!w.labels().some((l) => /-again$/.test(l)), 'no -again relay')
      // The full checks run watched (--long) in feat and in review, and their relays are timed from run.sh's stamps.
      const watchedCheck = (x) => [`'${config.check}'`, config.check].some((c) => x.start.includes(` --long ${c}`))
      ok(w.relays.some((x) => x.label === 'checks' && watchedCheck(x)) || r.reviews[0].checks.reused, "review's full check ran watched, or was reused")
      ok(w.relays.some((x) => x.label === 'check-build-1' && watchedCheck(x)), "feat's full check ran watched")
      eq(stale(w), [], 'no folder moved aside')
      w.result = r
    },
  },

  // 2. A triage that finds a file the files list misses blocks the build: no test author runs.
  blocked: {
    answers: { triage: (w) => triage(w, { missing: ['src/other.rs'] }) },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'blocked', 'status')
      ok(!w.labels().includes('test-author-1'), 'no test author ran')
      ok('attempts' in r, 'a stopped report gives attempts')
      ok(r.causes.length === 1 && r.causes[0].kind === 'blocked', 'the stop has its cause')
    },
  },

  // 3. The frozen hashes listed in another order are the same hashes: the objection reaches the arbiter.
  'hash-order': {
    answers: {
      'build-1': [
        (w) => w.stamped({ summary: 'objects', files: [], uncertainties: [], objections: [{ test: config.tests[0], constraint: 'c', why_not_required: 'w', simpler_design: 's' }] }),
        (w) => builds(w),
      ],
      'arbiter-build-1': (w) => w.stamped({ rulings: [{ test: config.tests[0], upheld: false, why: 'the story asks it' }] }),
    },
    before: {
      'objected-build-1': (w) => {
        const f = `${config.runDir('E01')}/runs/freeze-tests/out/1`
        const lines = w.read(f).trim().split('\n')
        ok(lines.length >= 2, 'the freeze hashed two files')
        w.write(f, `${lines.reverse().join('\n')}\n`)
      },
    },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      ok(w.labels().includes('arbiter-build-1'), 'the arbiter ruled')
      ok(!r.causes.some((c) => /changed the test files/.test(c.what)), 'no attempt counted as changing the tests')
      eq(r.attempts, 1, 'attempts')
    },
  },

  // 4. An attempt that really changes a frozen test is a failed attempt; the next restores it and passes.
  'tests-changed': {
    answers: {
      'build-1': (w) => {
        w.write(config.tests[0], `${w.read(config.tests[0])}// changed\n`)
        return builds(w)
      },
      'build-2': (w) => {
        w.write(config.tests[0], w.read(config.tests[0]).replace('// changed\n', ''))
        return builds(w)
      },
    },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      eq(r.attempts, 2, 'attempts')
      ok(r.causes.some((c) => c.kind === 'retry' && /changed the frozen test files/.test(c.what)), 'the changed tests are a retried attempt')
    },
  },

  // 5. A brace list in a test path is frozen as plain paths.
  braces: {
    answers: { 'test-author-1': (w) => author(w, [config.braced.written], [config.test(config.braced.paths)]) },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      eq(r.tests.tests, config.braced.paths, 'the tests')
      const frozen = w.read(`${config.runDir('E01')}/runs/freeze-tests/out/1`)
      for (const p of config.braced.paths) ok(frozen.includes(` ${p}\n`), `the freeze hashed ${p}`)
    },
  },

  // 6. A full check that prints far more than the filter keeps: every poll and every read stays under it.
  'big-output': {
    before: { 'build-1': (w) => w.mode('check', 'huge') },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      const check = relayOf(w, 'check-build-1')
      ok(check.length === 1, 'one relay for the check')
      ok(Math.max(...check[0].polls, ...check[0].reads) < CUT, `the check's poll and reads stay under ${CUT}: ${JSON.stringify(check[0])}`)
    },
  },

  // 7. Resume: a relay's folder already there with another run (still going) is stopped and moved aside; one with the
  // same commands that ended is taken as it is, and runs nothing again.
  resume: {
    async test(w) {
      const dir = `${config.runDir('E01')}/runs/red-test-author-1`
      const run = `${config.workflowDir}/run.sh`
      const pre = await bash(`${run} start ${dir} -- 'sleep 60'`, w.repo, w.env)
      ok(pre.code === 0, `the earlier run started: ${pre.err}`)
      const pid = w.read(`${dir}/pid`).trim()
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      ok(w.exists(`${dir}.stale-1`), 'the earlier folder was moved aside')
      ok(!fs.existsSync(`/proc/${pid}`) || /^\S+ \(\S+\) [ZX]/.test(fs.readFileSync(`/proc/${pid}/stat`, 'utf8')), 'the earlier run was stopped')
      // The same workflow again, as a resume after its last call: every relay's folder holds its own commands, ended.
      const outs = (d) => fs.readdirSync(path.join(w.repo, d, 'out')).length
      const before = outs(`${config.runDir('E01')}/runs/check-build-1`)
      const again = await w.feat()
      eq(again.status, 'done', 'status on the second run')
      eq(stale(w).length, 1, 'no other folder moved aside')
      eq(outs(`${config.runDir('E01')}/runs/check-build-1`), before, 'the check ran once')
      ok(relayOf(w, 'check-build-1').slice(-1)[0].started.out.startsWith('already started'), 'the second start started nothing')
    },
  },

  // 8. Review alone, of a modified file and an untracked directory: every file is reviewed; a diff that fails throws.
  review: {
    risk: 'low',
    // Its diff's first relay dies: another relay polls the same folder, and the diff is taken once.
    relay: { diff: ['dead', (w, p, n, v) => v] },
    async test(w) {
      w.write(config.code, 'pub fn answer() -> u32 {\n    7\n}\n')
      w.write('newdir/one.txt', 'one\n')
      w.write('newdir/two.txt', 'two\n')
      const runDir = path.join(w.repo, config.reviewDir('test'))
      const r = await w.run('review', { checkout: w.repo, runDir, size: 'S', risk: { level: 'low' }, target: 'local' })
      ok(r.assessment !== 'nothing to review', 'the change was reviewed')
      eq(r.files, 3, 'the changed files')
      ok(w.labels().includes('diff-relay-2'), "another relay polled the diff's folder")
      eq(r.lenses, config.lenses.S, 'the lenses')
      ok(w.relays.some((x) => x.label === 'checks' && [`'${config.check}'`, config.check].some((c) => x.start.includes(` -- --long ${c}`))), "review's full check ran watched")
      eq(r.checks.verdict, 'done', "the review's check verdict")
      const listed = fs.readFileSync(path.join(runDir, 'diff.patch.files'), 'utf8')
      const patch = fs.readFileSync(path.join(runDir, 'diff.patch'), 'utf8')
      for (const p of [config.code, 'newdir/one.txt', 'newdir/two.txt']) ok(listed.includes(p) && patch.includes(`+++ b/${p}`), `${p} is listed and in the patch`)
      everyStepTimed(r)
      let threw = null
      try {
        await w.run('review', { checkout: w.repo, runDir: path.join(w.repo, config.reviewDir('bad')), size: 'S', risk: { level: 'low' }, target: 'nope...nada' })
      } catch (e) {
        threw = String(e)
      }
      ok(threw && /diff command failed/.test(threw), `a failed diff throws: ${threw}`)
    },
  },

  // 9. The retro reads two saved reports, a done one and a blocked one.
  retro: {
    async test(w) {
      const one = new World('retro-happy', scenarios.happy)
      one.make()
      await scenarios.happy.test(one)
      const two = new World('retro-blocked', scenarios.blocked)
      two.make()
      const blockedResult = await two.feat()
      w.write(`${config.runDir('E01')}/result.json`, JSON.stringify(one.result))
      w.write(`${config.runDir('E02')}/result.json`, JSON.stringify({ ...blockedResult, epic: 'E02' }))
      w.scenario.answers = {
        list: async (wd, prompt) => {
          const cmd = prompt.match(/`(timeout [^`]*reports\.sh)`/)[1]
          const r = await bash(cmd, wd.repo, wd.env)
          return { paths: r.out.split('\n').filter(Boolean) }
        },
        '/^state-/': async (wd, prompt) => {
          const cmd = prompt.match(/`(timeout [^`]*state\.sh)`/)[1]
          const r = await bash(cmd, wd.repo, wd.env)
          return { exit: r.code, lines: r.out.split('\n').filter(Boolean) }
        },
        guardrails: (wd) => wd.stamped({ written: [], skipped: [] }),
        '/^read:/': (wd, prompt) => {
          const file = prompt.match(/^Read (\S+) with the Read tool/)[1]
          const rep = JSON.parse(fs.readFileSync(file, 'utf8'))
          const size = rep.size || {}
          return {
            epic: rep.epic,
            status: rep.status,
            declared: size.declared || null,
            triage: size.triage || (rep.triage ? rep.triage.size : null),
            built: size.built || null,
            risk: size.risk || (rep.triage ? rep.triage.risk : null),
            actual: size.actual || null,
            attempts: rep.attempts ?? null,
            causes: (rep.causes || []).map((c) => ({ kind: c.kind, step: c.step, lens: c.lens || null, what: c.what, cause: c.cause, evidence: c.evidence, start: c.start, end: c.end })),
            timing: (rep.timing || []).map((t) => ({ step: t.step, phase: t.phase, model: t.model || null, effort: t.effort || null, start: t.start, end: t.end, verdict: t.verdict || null, load: t.load || null })),
            findings: (rep.reviews || []).flatMap((rv, i) => (rv.findings || []).map((f) => ({ review: i + 1, lens: f.lens, kept: f.kept, severity: f.severity }))),
          }
        },
      }
      const r = await w.run('retro', { checkout: w.repo })
      eq(r.runs.length, 2, 'the runs read')
      ok(r.timing && r.timing.phasesByModel, "the retro's timing gives each phase by model")
    },
  },

  // 10. A relay whose poll was not final, and one that died (the tool's limit): another relay polls the same folder,
  // and nothing costs an attempt or runs twice.
  'relay-not-final': {
    relay: {
      'freeze-tests': [(w, p, n, v) => ({ ...v, final: false }), (w, p, n, v) => v],
      'check-build-1': ['dead', (w, p, n, v) => v],
    },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      eq(r.attempts, 1, 'attempts')
      ok(w.labels().includes('freeze-tests-relay-2') && w.labels().includes('check-build-1-relay-2'), 'another relay polled each folder')
      eq(fs.readdirSync(path.join(w.repo, config.runDir('E01'), 'runs/check-build-1/out')).filter((f) => /^\d+$/.test(f)).length, 4, 'the check ran once')
      eq(stale(w), [], 'no folder moved aside')
    },
  },

  // 11. Relay failures (none, then a result without its reads) are retried as relays alone, a bounded number of times,
  // before any attempt is spent; past the bound the run counts as lost and the build stops as the runner's.
  'relay-bounded': {
    relay: {
      'check-build-1': ['dead', (w, p, n, v) => ({ ...v, reads: [] }), (w, p, n, v) => v],
      'done-check': 'dead',
    },
    async test(w) {
      const r = await w.feat()
      eq(w.labels().filter((l) => l === 'build-1').length, 1, 'one implementer call')
      ok(w.labels().includes('check-build-1-relay-3'), 'a third relay on the check')
      eq(r.status, 'escalate', 'the done check, whose relays all died, stops the build')
      ok(/runner did not report|relays/.test(r.why), `the stop is the runner's: ${r.why}`)
      eq(r.attempts, 1, 'attempts')
    },
  },

  // 12. A slow check (output that keeps moving, past more than one poll window) is done, never hung.
  slow: {
    env: { LOOP_WATCH_QUIET: '3', LOOP_WATCH_WAIT: '2', LOOP_RUN_WAIT: '2' },
    before: { 'build-1': (w) => w.mode('check', 'slow') },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      eq(r.checkRuns[0].verdict, 'done', "the check's verdict")
      ok(relayOf(w, 'check-build-1')[0].polls.length >= 2, 'the check took more than one poll')
    },
  },

  // 14. A hung check (an environment verdict) runs again once, under a label of its own, and costs no attempt.
  'hung-once': {
    env: { LOOP_WATCH_QUIET: '3', LOOP_WATCH_WAIT: '2', LOOP_RUN_WAIT: '2' },
    before: { 'build-1': (w) => w.mode('check', 'hang-once') },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      eq(r.attempts, 1, 'attempts')
      ok(w.labels().includes('check-build-1-rerun'), 'the check ran again')
      ok(r.timing.some((t) => t.verdict === 'hung'), 'the hung run is in the timing')
    },
  },

  // A driver that starts late (after start stopped waiting for it) is waited on: start says it is still starting, the
  // poll waits for it, and nothing is moved aside or started twice.
  'late-start': {
    env: { LOOP_RUN_START_DELAY: '2', LOOP_RUN_START_WAIT: '5' },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      eq(r.attempts, 1, 'attempts')
      ok(w.relays.some((x) => /still starting/.test(x.started.out)), 'a start said it was still starting')
      eq(stale(w), [], 'no folder moved aside')
      ok(!w.labels().some((l) => /-relay-\d+$|-rerun$/.test(l)), 'no relay or run repeated')
    },
  },

  // The fix round answers two of four kept findings: the other two are unfixed in the result; at medium risk, below
  // its threshold, the build is done; at high risk, at its threshold, it stops.
  unfixed: {
    answers: {
      triage: (w) => triage(w, { triggers: [{ trigger: config.trigger, where: 'x' }] }),
      'lens:correctness': (w) => w.stamped({ findings: [{ severity: 'medium', file: config.code, line: 1, what: 'F1', why: 'w', evidence: 'e' }] }),
      'lens:docs': (w) => w.stamped({ findings: [0, 1].map((i) => ({ severity: 'low', file: config.code, line: 2, what: `F${i + 2}`, why: 'w', evidence: 'e' })) }),
      'lens:security': (w) => w.stamped({ findings: [{ severity: 'medium', file: config.code, line: 3, what: 'F4', why: 'w', evidence: 'e' }] }),
      'fix-1-1': (w) => w.stamped({ answers: [{ id: 'F2', outcome: 'fixed', how: 'h' }, { id: 'F3', outcome: 'fixed', how: 'h' }], files: [config.code], objections: [] }),
    },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status at medium risk')
      eq(r.unfixed.map((f) => f.id).sort(), ['F1', 'F4'], 'the unfixed findings')
      const high = new World('unfixed-high', { ...w.scenario, risk: 'high' })
      high.make()
      const h = await high.feat()
      high.problems.forEach((p) => w.problem(`high: ${p}`))
      eq(h.status, 'escalate', 'status at high risk')
      eq(h.unfixed.map((f) => f.id).sort(), ['F1', 'F4'], 'the unfixed findings at high risk')
    },
  },

  // A review whose checks gave no result runs again once: never a fix round.
  'review-null-checks': {
    relay: { 'tree-hash': ['dead', 'dead', 'dead', (w, p, n, v) => v], checks: ['dead', 'dead', 'dead', (w, p, n, v) => v] },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      ok(!w.labels().some((l) => /^fix-/.test(l)), 'no fix round')
      ok(fs.existsSync(path.join(w.repo, config.runDir('E01'), 'review-1-again')), 'the review ran again')
    },
  },

  // A comparison of the frozen tests that gives no result is the runner's failure: no attempt spent, no objection
  // dropped as changed tests.
  'null-hashes': {
    answers: {
      'build-1': (w) => w.stamped({ summary: 'objects', files: [], uncertainties: [], objections: [{ test: config.tests[0], constraint: 'c', why_not_required: 'w', simpler_design: 's' }] }),
    },
    relay: { 'objected-build-1': 'dead' },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'escalate', 'status')
      ok(/could not be compared/.test(r.why), `the stop is the runner's: ${r.why}`)
      ok(!r.causes.some((c) => /changed the test files/.test(c.what)), 'no attempt counted as changing the tests')
      ok(!w.labels().includes('build-2'), 'no attempt spent')
    },
  },

  // A test command in a form the workflow does not run goes back to the author once.
  forms: {
    answers: { 'test-author-1': (w) => author(w, config.tests, [config.oddTest]), 'test-author-1-forms': (w) => author(w) },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      ok(w.labels().includes('test-author-1-forms'), 'the author was asked again')
    },
  },

  // The done check reuses the last passing full check while the tree is unchanged, and accepts every check form.
  'done-reuse': {
    answers: { triage: (w) => triage(w, { done_check: { holds: true, why: 'w', commands: [config.check, ...config.extraChecks] } }) },
    async test(w) {
      const r = await w.feat({ done_when: [config.check, ...config.extraChecks].map((c) => `\`${c}\``).join(' and ') + ' pass' })
      eq(r.status, 'done', 'status')
      ok(r.doneCheck[0].reused === true, 'the full check was reused')
      eq(r.doneCheck.length, 1 + config.extraChecks.length, 'every done check command reported')
      ok(r.doneCheck.slice(1).every((x) => x.verdict === 'done' && x.exit === 0), 'the other forms ran and passed')
    },
  },

  // A relay that changed a stamp, or cut a read, is caught by run.sh's sig and byte counts, and another relay polls.
  tampered: {
    relay: {
      'freeze-tests': [(w, p, n, v) => ({ ...v, runs: v.runs.map((x) => ({ ...x, start: '2026-01-01T00:00:00Z' })) }), (w, p, n, v) => v],
      'red-test-author-1': [(w, p, n, v) => ({ ...v, reads: v.reads.map((x) => ({ ...x, text: x.text.slice(40) })) }), (w, p, n, v) => v],
    },
    async test(w) {
      const r = await w.feat()
      eq(r.status, 'done', 'status')
      ok(w.labels().includes('freeze-tests-relay-2') && w.labels().includes('red-test-author-1-relay-2'), 'each tampered relay was polled again')
      ok(r.causes.some((c) => /sig/.test(c.what)) && r.causes.some((c) => /cut or changed/.test(c.what)), 'both are retries the runner caused')
    },
  },
}

const main = async () => {
  const only = process.argv.slice(2)
  const names = Object.keys(scenarios).filter((n) => !only.length || only.includes(n))
  fs.mkdirSync(base, { recursive: true })
  let failed = 0
  const runOne = async (name) => {
    const s = scenarios[name]
    const w = new World(name, s)
    const t0 = RealDate.now()
    try {
      if (!s.noRepo) w.make()
      await s.test(w)
      if (w.problems.length) throw new Error(w.problems.join('\n    '))
      return `ok    ${name} (${((RealDate.now() - t0) / 1000).toFixed(1)}s)`
    } catch (e) {
      failed++
      return `FAIL  ${name}: ${e && e.stack ? e.stack.split('\n').slice(0, 3).join('\n    ') : e}${w.problems.length ? `\n    ${w.problems.join('\n    ')}` : ''}`
    }
  }
  // A few at once: each has its own checkout, and most of their time is run.sh's polls.
  const queue = [...names]
  const lines = {}
  await Promise.all(
    Array.from({ length: 6 }, async () => {
      while (queue.length) {
        const name = queue.shift()
        lines[name] = await runOne(name)
        console.log(lines[name])
      }
    }),
  )
  console.log(`\n${names.length - failed} of ${names.length} scenarios passed`)
  process.exit(failed ? 1 : 0)
}
await main()
