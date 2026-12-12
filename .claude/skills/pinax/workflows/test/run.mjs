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
import config, { loadProject } from './config.mjs'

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
    this.dir = path.join(base, scenario.dirName || name)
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
  // A mode of the fake dev script's check (see fake-dev.sh).
  mode(command, value) {
    fs.writeFileSync(path.join(this.repo, '.git', 'fake', command), value)
  }
  // The directory of a run, by its label: the one named `<label>-<key>`, the latest when there are several.
  runDir(label, root = path.join(this.repo, config.runDir('E01'), 'runs')) {
    const all = fs.existsSync(root) ? fs.readdirSync(root).filter((d) => new RegExp(`^${label}-[0-9a-f]{8}$`).test(d)) : []
    all.sort((a, b) => fs.statSync(path.join(root, a)).mtimeMs - fs.statSync(path.join(root, b)).mtimeMs)
    return all.length ? path.join(root, all[all.length - 1]) : null
  }
  runDirs(label, root = path.join(this.repo, config.runDir('E01'), 'runs')) {
    return fs.existsSync(root) ? fs.readdirSync(root).filter((d) => new RegExp(`^${label}-[0-9a-f]{8}$`).test(d)) : []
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

  // A command as the Bash tool gives an agent its output: leading blank lines stripped, and, past the ~2,000 characters
  // the command-output filter (rtk) keeps, cut there with a `[+N chars]` marker. Every relay sees run.sh through it.
  async tool(cmd) {
    const r = await bash(cmd, this.repo, this.env)
    let text = (r.out + r.err).replace(/^(?:[ \t]*\n)+/, '')
    const whole = text.length
    if (whole > CUT) text = `${text.slice(0, CUT)}\n[+${whole - CUT} chars]`
    return { code: r.code, text, whole, out: r.out }
  }
  // A relay, as an agent would run it: start, then poll until final, each through the Bash tool (tool()). It returns
  // the last poll's JSON as the agent read it; a poll it cannot read (cut, garbled) leaves it nothing valid to return.
  // A scenario's slip (slip: {label: k}) makes the agent copy one character wrong in its k-th relay of that run.
  async relay(prompt, label) {
    const start = (prompt.match(/^(timeout -k \S+ \S+ \S*run\.sh start .*)$/m) || [])[1]
    const poll = (prompt.match(/`(timeout -k \S+ \S+ \S*run\.sh poll [^`]*)`/) || [])[1]
    if (!start || !poll) throw new Error(`relay ${label}: no start or poll command in its prompt`)
    if (/run\.sh tail /.test(prompt)) this.problem(`relay ${label}: its prompt still asks for a read`)
    const record = { label, start, poll, polls: [], whole: [] }
    this.relays.push(record)
    const started = await this.tool(start)
    record.started = started
    if (started.whole > CUT) this.problem(`relay ${label}: start printed ${started.whole} characters`)
    let result = null
    for (let i = 0; i < 400; i++) {
      const p = await this.tool(poll)
      record.polls.push(p.whole)
      if (p.whole > CUT) this.problem(`relay ${label}: a poll printed ${p.whole} characters, past ${CUT}`)
      try {
        result = JSON.parse(p.text)
      } catch {
        result = null
      }
      if (result && result.final === true) break
      if (!result && p.code !== 75) break
    }
    record.result = result
    if (!result) return { final: false, count: 0, digest: '', t0: '', moved: 0, sig: '', runs: [] }
    return result
  }
  // One character copied wrong: a digit of the sig.
  slip(v) {
    const c = v.sig.slice(-1)
    return { ...v, sig: v.sig.slice(0, -1) + (c === '0' ? '1' : '0') }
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
        const slips = this.scenario.slip && this.scenario.slip[run]
        if (v && slips !== undefined && [].concat(slips).includes(k)) v = this.slip(v)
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

  async run(script, args, risk = () => this.scenario.risk || 'medium', nested = false, file = path.join(this.repo, config.workflowDir, config.scripts[script])) {
    this.loaded = [...(this.loaded || []), file]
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
      // The project's config: a script that only returns its specifics.
      if (/\/config[^/]*\.js$/.test(String(ref.scriptPath))) return loadProject(ref.scriptPath)
      const name = Object.entries(config.scripts).find(([, f]) => ref.scriptPath && ref.scriptPath.endsWith(`/${f}`))
      if (!name) throw new Error(`workflow(): unknown script ${JSON.stringify(ref)}`)
      return this.run(name[0], a, risk, true, ref.scriptPath)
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
      configScript: path.join(this.repo, config.workflowDir, this.scenario.configFile || 'config.js'),
    }
  }
  async feat(epic) {
    const args = this.featArgs(epic)
    fs.mkdirSync(args.runDir, { recursive: true })
    return this.run('feat', args)
  }
}

// The answers every scenario shares unless it gives its own: a triage of size S and medium risk whose done check is the
// first test, a test author whose tests are red (config.redTest), an implementer that makes them pass
// (config.builtCode), lenses that find nothing, and a causes agent that names a cause for every item.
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
const author = (w, tests = config.tests, commands = [config.test(tests)], body = () => config.redTest) => {
  for (const t of tests.filter((t) => !t.includes('{'))) w.write(t.split('::')[0], `${body(t)}// ${w.name}\n`)
  return w.stamped({ tests, commands, criteria: [{ criterion: 'AC1', proven_by: tests[0] }], not_tested: [], stand_ins: [] })
}
const builds = (w, extra = {}) => {
  w.write(config.code, config.builtCode)
  return w.stamped({ summary: 'built it', files: [config.code], uncertainties: [], objections: [], ...extra })
}
const objects = (w, test = config.tests[0]) =>
  w.stamped({ summary: 'objects', files: [], uncertainties: [], objections: [{ test, constraint: 'c', why_not_required: 'w', simpler_design: 's' }] })
const nothing = (w) => w.stamped({ findings: [] })
const finding = (severity, what) => ({ severity, file: config.code, line: 1, what, why: 'w', evidence: 'e' })
const defaults = {
  triage: (w) => triage(w),
  '/^test-author-\\d+$/': (w) => author(w),
  '/^build-\\d+$/': (w) => builds(w),
  '/^lens:/': (w) => nothing(w),
  verify: (w, prompt) => w.stamped({ verdicts: [...prompt.matchAll(/"id": "(F\d+)"/g)].map((m) => ({ id: m[1], keep: true, evidence: 'it is real' })) }),
  causes: (w, prompt) => w.stamped({ causes: [...new Set([...prompt.matchAll(/"id": "(C\d+)"/g)].map((m) => m[1]))].map((id) => ({ id, cause: 'runner', evidence: 'the scenario said so' })) }),
}

const ok = (cond, what) => {
  if (!cond) throw new Error(what)
}
const eq = (a, b, what) => ok(JSON.stringify(a) === JSON.stringify(b), `${what}: ${JSON.stringify(a)}, not ${JSON.stringify(b)}`)
// A result's status, with its why when it is not the one expected.
const status = (r, want) => ok(r.status === want, `status: ${r.status}, not ${want}: ${r.why || ''}`)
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
const lastCause = (r) => (r.causes && r.causes.length ? r.causes[r.causes.length - 1] : {})
const maxPoll = (rs) => Math.max(0, ...rs.flatMap((r) => r.polls))
const quoted = (s) => `'${s}'`
const watchedCheck = (x) => [quoted(config.check), config.check].some((c) => x.start.includes(` --long ${c}`))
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
const src = (s) => fs.readFileSync(path.join(checkout, config.workflowDir, config.scripts[s]), 'utf8')
const HANG = { LOOP_WATCH_QUIET: '3', LOOP_WATCH_WAIT: '2', LOOP_RUN_WAIT: '2' }
// The upheld objection's answers: the implementer objects to the first test, the arbiter upholds it, the author
// narrows it (still red against the code before the build), and the implementer then builds.
const upheld = {
  'build-1': [(w) => objects(w), (w) => builds(w)],
  'arbiter-build-1': (w) => w.stamped({ rulings: [{ test: config.tests[0], upheld: true, why: 'the story does not ask it' }] }),
  'narrow-build-1-1': (w) => author(w, config.tests, [config.test(config.tests)], (t) => (t === config.tests[0] ? `${config.redTest}// narrowed\n` : config.redTest)),
}

const scenarios = {
  // The model and the effort of every role, in the workflows' tables, are the ones config gives.
  roles: {
    noRepo: true,
    async test() {
      eq(literal(src('feat'), 'ROLES'), config.roles.feat, "feat's ROLES")
      const risks = literal(src('feat'), 'RISKS')
      eq(Object.fromEntries(Object.entries(risks).map(([k, v]) => [k, { model: v.model, effort: v.effort }])), config.roles.risks, "feat's RISKS")
      eq(literal(src('review'), 'ROLES'), config.roles.review, "review's ROLES")
      eq(literal(src('retro'), 'ROLES'), config.roles.retro, "retro's ROLES")
      eq(literal(src('review'), 'LENSES'), config.lenses, "review's LENSES")
    },
  },

  // The dev script's stand-in takes only the arguments the real one takes, so no scenario passes on a command the
  // real one would refuse.
  'dev-args': {
    async test(w) {
      for (const [cmd, code] of config.devArgs) {
        const r = await bash(cmd, w.repo, w.env)
        eq(r.code, code, `${cmd} exits`)
      }
    },
  },

  // run.sh's red fact, by the workflow's own patterns, on each runner's output.
  'red-patterns': {
    async test(w) {
      const pats = config.project.red
      const cases = config.redCases
      const dir = 'tmp/red-patterns'
      const q = (s) => `'${s.split("'").join("'\\''")}'`
      const start = `${config.workflowDir}/run.sh start ${dir} --red ${q(pats.red)} --not-red ${q(pats.notRed)} -- ${cases.map((c) => `--fact red ${q(c.command)}`).join(' ')}`
      const started = await bash(start, w.repo, w.env)
      ok(started.code === 0, `run.sh started: ${started.err}`)
      const polled = JSON.parse((await bash(`${config.workflowDir}/run.sh poll ${dir}`, w.repo, w.env)).out)
      eq(polled.runs.map((x) => x[6]), cases.map((c) => (c.red ? 'red' : 'no')), 'the red facts')
    },
  },

  // 1. The happy path: size M, medium risk with a trigger: done, reviewed with M's lenses and the risk's, every step
  // timed with its model and effort, the actual size measured, the loop run from its copy.
  happy: {
    answers: { triage: (w) => triage(w, { size: 'M', triggers: [{ trigger: config.trigger, where: 'the workflows' }] }) },
    async test(w) {
      const r = await w.feat({ size: 'M' })
      status(r, 'done')
      eq(r.reviews[0].lenses, [...config.lenses.M, ...config.riskLenses], "the review's lenses")
      eq(r.reviews[0].assessment, 'approve', "the review's assessment")
      everyStepTimed(r)
      ok(r.timing.some((t) => t.model === 'opus') && r.timing.some((t) => t.model === 'sonnet'), 'timing records both opus and sonnet steps')
      ok(r.size.actual && r.size.actual.code.files >= 1, `the actual size was measured: ${JSON.stringify(r.size.actual)}`)
      eq(r.attempts, 1, 'attempts')
      eq(r.knobs.roles, config.roles.feat, "the report's roles")
      ok('usage' in r, 'the result has a usage field for the session to fill')
      eq(r.loop.summary, 'loop: clean', 'the loop summary')
      eq(r.loop.faults, [], 'no loop fault')
      ok(w.calls.find((c) => c.label === 'triage').prompt.includes(config.sizeRule), "the triage's prompt gives the size rules word for word")
      ok(w.relays.some((x) => x.label === 'check-build-1' && watchedCheck(x)), "feat's full check ran watched")
      ok(r.reviews[0].checks.reused || w.relays.some((x) => x.label === 'checks' && watchedCheck(x)), "review's full check ran watched, or was reused")
      ok(w.loaded.some((f) => f.includes(`${config.runDir('E01')}/loop/`)), 'review ran from the loop copy')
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

  // 3. The frozen hashes in another order are the same hashes: the objection reaches the arbiter.
  'hash-order': {
    answers: {
      'build-1': [(w) => objects(w), (w) => builds(w)],
      'arbiter-build-1': (w) => w.stamped({ rulings: [{ test: config.tests[0], upheld: false, why: 'the story asks it' }] }),
    },
    before: {
      'objected-build-1': (w) => {
        const f = path.join(w.runDir('freeze-tests'), 'out', '1')
        const lines = fs.readFileSync(f, 'utf8').trim().split('\n')
        ok(lines.length >= 2, 'the freeze hashed two files')
        fs.writeFileSync(f, `${lines.reverse().join('\n')}\n`)
      },
    },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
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
      status(r, 'done')
      eq(r.attempts, 2, 'attempts')
      ok(r.causes.some((c) => c.kind === 'retry' && /changed the frozen test files/.test(c.what)), 'the changed tests are a retried attempt')
    },
  },

  // 5. A brace list in a test path is frozen as plain paths.
  braces: {
    answers: { 'test-author-1': (w) => author(w, [config.braced.written], [config.test(config.braced.paths)]) },
    before: { 'build-1': (w) => config.braced.paths.forEach((p) => w.write(p, `${config.redTest}// braces\n`)) },
    async test(w) {
      config.braced.paths.forEach((p) => w.write(p, `${config.redTest}// braces\n`))
      const r = await w.feat()
      status(r, 'done')
      eq(r.tests.tests, config.braced.paths, 'the tests')
      const frozen = fs.readFileSync(path.join(w.runDir('freeze-tests'), 'out', '1'), 'utf8')
      for (const p of config.braced.paths) ok(frozen.includes(` ${p}\n`), `the freeze hashed ${p}`)
    },
  },

  // A test named path::name freezes its file.
  'path-name': {
    answers: { 'test-author-1': (w) => author(w, [`${config.tests[0]}::it`, config.tests[1]], [config.test([`${config.tests[0]}::it`, config.tests[1]])]) },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      const frozen = fs.readFileSync(path.join(w.runDir('freeze-tests'), 'out', '1'), 'utf8')
      ok(frozen.includes(` ${config.tests[0]}\n`), 'the freeze hashed the test file of path::name')
    },
  },

  // 6. A full check that prints far more than the filter keeps: every poll stays under it.
  'big-output': {
    before: { 'build-1': (w) => w.mode('check', 'huge') },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(maxPoll(relayOf(w, 'check-build-1')) < CUT, `the check's polls stay under ${CUT}`)
    },
  },

  // 25 test paths, one red run each, and a done check of all 25 after a run no relay reported (stopped first, in the
  // same list): every poll stays under the filter's cut.
  'poll-25': {
    answers: {
      'test-author-1': (w) => author(w, config.many(25), [config.test(config.many(25))]),
      triage: (w) => triage(w, { done_check: { holds: true, why: 'w', commands: [config.check, ...config.many(25).map((t) => config.test([t]))] } }),
    },
    relay: { 'done-tree-hash': 'dead' },
    async test(w) {
      const r = await w.feat({ files: [config.code, ...config.many(25)] })
      status(r, 'done')
      const red = relayOf(w, 'red-test-author-1')
      eq(red[0].result.runs.length, 25, 'one red run per test')
      const done = relayOf(w, 'done-check')
      ok(done[0].start.includes('run.sh stop '), 'the done check stops the unsettled run first')
      eq(done[0].result.runs.length, 27, 'the done check ran the stop, the full check and 25 tests')
      ok(maxPoll([...red, ...done]) < CUT, `every poll stays under ${CUT}: ${maxPoll([...red, ...done])}`)
    },
  },

  // Each test runs red on its own: two paths where one passes are not red.
  'per-path-red': {
    answers: { 'test-author-1': (w) => author(w, config.tests, [config.test(config.tests)], (t) => (t === config.tests[1] ? config.passingTest : config.redTest)) },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(relayOf(w, 'red-test-author-1')[0].result.runs.length, 2, 'one red run per test')
      ok(w.labels().includes('test-author-2'), 'the author was asked again')
    },
  },

  // A test file the dev script does not find is never red.
  'no-test-file': {
    answers: {
      'test-author-1': (w) => {
        const a = author(w, [config.tests[0], config.missingTest], [config.test([config.tests[0], config.missingTest])])
        fs.rmSync(path.join(w.repo, config.missingTest))
        return a
      },
    },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(w.labels().includes('test-author-2'), 'the author was asked again')
    },
  },

  // A test that does not compile is not red: the not-red round.
  'compile-error': {
    answers: { 'test-author-1': (w) => author(w, config.tests, [config.test(config.tests)], () => config.brokenTest) },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(r.causes.some((c) => c.kind === 'retry' && /not red/.test(c.what)), 'the not-red round is a retry')
    },
  },

  // 7. Resume: a run whose test author ran fresh (new answers, the same paths) gets fresh runs for the red run, the
  // freeze and the comparisons, never the earlier tree's results; the loop's copy, made before any answer, is kept.
  'resume-fresh': {
    answers: {
      triage: (w) => ({ ...triage(w), start: '2026-12-12T09:00:00Z', end: '2026-12-12T09:00:01Z' }),
      'test-author-1': (w) => (w.phase === 2 ? author(w, config.tests, [config.test(config.tests)], () => config.passingTest) : author(w)),
    },
    async test(w) {
      const first = await w.feat()
      eq(first.status, 'done', 'status of the first run')
      const reds = w.runDirs('red-test-author-1')
      git(w.repo, 'checkout', '-q', '--', '.')
      git(w.repo, 'clean', '-fdq')
      w.phase = 2
      const second = await w.feat()
      eq(second.status, 'done', 'status of the resumed run')
      eq(w.runDirs('red-test-author-1').length, reds.length + 1, 'the red run ran fresh')
      eq(w.runDirs('freeze-tests').length, 2, 'the freeze ran fresh')
      eq(w.runDirs('loop').length, 1, "the loop's copy was kept")
      ok(w.labels().includes('test-author-2'), 'the fresh tests, not red, went back to the author')
    },
  },

  // 8. Review alone, of a modified file and an untracked directory: every file is reviewed; a diff that fails throws.
  // Its diff's first relay dies: another relay polls the same folder.
  review: {
    risk: 'low',
    relay: { diff: ['dead', (w, p, n, v) => v] },
    async test(w) {
      w.write(config.code, config.otherCode)
      w.write('newdir/one.txt', 'one\n')
      w.write('newdir/two.txt', 'two\n')
      const runDir = path.join(w.repo, config.reviewDir('test'))
      const r = await w.run('review', { checkout: w.repo, runDir, size: 'S', risk: { level: 'low' }, target: 'local', configScript: path.join(w.repo, config.workflowDir, 'config.js') })
      ok(r.assessment !== 'nothing to review', 'the change was reviewed')
      eq(r.files, 3, 'the changed files')
      ok(w.labels().includes('diff-relay-2'), "another relay polled the diff's folder")
      eq(r.lenses, config.lenses.S, 'the lenses')
      ok(w.relays.some((x) => x.label === 'checks' && watchedCheck(x)), "review's full check ran watched")
      eq(r.checks.verdict, 'done', "the review's check verdict")
      const listed = fs.readFileSync(path.join(runDir, 'diff.patch.files'), 'utf8')
      const patch = fs.readFileSync(path.join(runDir, 'diff.patch'), 'utf8')
      for (const p of [config.code, 'newdir/one.txt', 'newdir/two.txt']) ok(listed.includes(p) && patch.includes(`+++ b/${p}`), `${p} is listed and in the patch`)
      everyStepTimed(r)
      let threw = null
      try {
        await w.run('review', { checkout: w.repo, runDir: path.join(w.repo, config.reviewDir('bad')), size: 'S', risk: { level: 'low' }, target: 'nope...nada', configScript: path.join(w.repo, config.workflowDir, 'config.js') })
      } catch (e) {
        threw = String(e)
      }
      ok(threw && /diff command failed/.test(threw), `a failed diff throws: ${threw}`)
    },
  },

  // 9. The retro reads two saved reports, a done one with its usage and a blocked one without.
  retro: {
    async test(w) {
      const one = new World('retro-happy', scenarios.happy)
      one.make()
      await scenarios.happy.test(one)
      one.problems.forEach((p) => w.problem(`retro-happy: ${p}`))
      const two = new World('retro-blocked', scenarios.blocked)
      two.make()
      const blockedResult = await two.feat()
      const loopOf = (counts) => ({ faults: [], counts, minutes: 2, agents: 1, tokens: null, relays: [], summary: 'x' })
      w.write(`${config.runDir('E01')}/result.json`, JSON.stringify({ ...one.result, usage: { subagent_tokens: 120000, agents: 9, tool_uses: 80, duration_ms: 600000 }, loop: loopOf({ hung: 1, 'rejected-relay': 1 }) }))
      w.write(`${config.runDir('E02')}/result.json`, JSON.stringify({ ...blockedResult, epic: 'E02', usage: null, loop: loopOf({ hung: 2 }) }))
      w.scenario.answers = {
        list: async (wd, prompt) => {
          const cmd = prompt.match(/`(timeout [^`]*reports\.sh[^`]*)`/)[1]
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
            usage: rep.usage || null,
            loop: rep.loop ? { counts: rep.loop.counts, minutes: rep.loop.minutes } : null,
            causes: (rep.causes || []).map((c) => ({ kind: c.kind, step: c.step, lens: c.lens || null, what: c.what, cause: c.cause, evidence: c.evidence, start: c.start, end: c.end })),
            timing: (rep.timing || []).map((t) => ({ step: t.step, phase: t.phase, model: t.model || null, effort: t.effort || null, start: t.start, end: t.end, verdict: t.verdict || null, load: t.load || null })),
            findings: (rep.reviews || []).flatMap((rv, i) => (rv.findings || []).map((f) => ({ review: i + 1, lens: f.lens, kept: f.kept, severity: f.severity }))),
          }
        },
      }
      const r = await w.run('retro', { checkout: w.repo, configScript: path.join(w.repo, config.workflowDir, 'config.js') })
      eq(r.runs.length, 2, 'the runs read')
      ok(r.timing && r.timing.phasesByModel, "the retro's timing gives each phase by model")
      ok(r.tokens && r.tokens.byEpic && r.tokens.byEpic.E01 === 120000, `the retro sums tokens per epic: ${JSON.stringify(r.tokens)}`)
      ok(r.tokens.unknown.includes('E02'), 'a run with no usage is listed as unknown')
      ok(r.tokens.byPhase && Object.keys(r.tokens.byPhase).length, 'tokens per phase')
      eq(r.loop.epic, ['the loop fault hung'], 'a loop fault kind in two runs is proposed; one in one run is not')
    },
  },

  // 10. A relay whose poll was not final, and one that died: another relay polls the same folder, nothing costs an
  // attempt or runs twice.
  'relay-not-final': {
    relay: {
      'freeze-tests': [(w, p, n, v) => ({ ...v, final: false }), (w, p, n, v) => v],
      'check-build-1': ['dead', (w, p, n, v) => v],
    },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.attempts, 1, 'attempts')
      ok(w.labels().includes('freeze-tests-relay-2') && w.labels().includes('check-build-1-relay-2'), 'another relay polled each folder')
      eq(fs.readdirSync(path.join(w.runDir('check-build-1'), 'out')).filter((f) => /^\d+$/.test(f)).length, 4, 'the check ran once')
      eq(stale(w), [], 'no folder moved aside')
    },
  },

  // 11. Relay failures (none, a result missing a run) are retried as relays alone, a bounded number of times, before
  // any attempt is spent; past the bound the run is lost and the build stops as the runner's.
  'relay-bounded': {
    relay: {
      'check-build-1': ['dead', (w, p, n, v) => ({ ...v, runs: v.runs.slice(1) }), (w, p, n, v) => v],
      'done-check': 'dead',
    },
    async test(w) {
      const r = await w.feat()
      eq(w.labels().filter((l) => l === 'build-1').length, 1, 'one implementer call')
      ok(w.labels().includes('check-build-1-relay-3'), 'a third relay on the check')
      eq(r.status, 'escalate', 'the done check, whose relays all died, stops the build')
      eq(r.attempts, 1, 'attempts')
    },
  },

  // A relay that changed a stamp, or copied one character wrong, is caught by run.sh's sig: another relay polls.
  tampered: {
    relay: { 'freeze-tests': [(w, p, n, v) => ({ ...v, runs: v.runs.map((x) => [x[0], x[1], x[2], x[3] + 1, x[4], x[5], x[6]]) }), (w, p, n, v) => v] },
    slip: { 'red-test-author-1': 0 },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(w.labels().includes('freeze-tests-relay-2') && w.labels().includes('red-test-author-1-relay-2'), 'each bad relay was polled again')
      ok(r.causes.filter((c) => /sig/.test(c.what)).length >= 2, 'both are retries the runner caused')
    },
  },

  // 12. A slow check (output that keeps moving past more than one poll window) is done, never hung.
  slow: {
    env: HANG,
    before: { 'build-1': (w) => w.mode('check', 'slow') },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.checkRuns[0].verdict, 'done', "the check's verdict")
      ok(relayOf(w, 'check-build-1')[0].polls.length >= 2, 'the check took more than one poll')
    },
  },

  // A check busy on the CPU with no output at all is slow, not hung.
  busy: {
    env: HANG,
    before: { 'build-1': (w) => w.mode('check', 'busy') },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.checkRuns[0].verdict, 'done', "the check's verdict")
    },
  },

  // The same, busy in a session of its own (as bwrap --new-session runs cargo): its CPU is still the run's.
  'busy-setsid': {
    env: HANG,
    before: { 'build-1': (w) => w.mode('check', 'busy-setsid') },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.checkRuns[0].verdict, 'done', "the check's verdict")
    },
  },

  // The loop's own faults: a rejected relay and a hung check run again are each in loop.faults, counted, with the
  // relay retry that followed the rejection.
  'loop-faults': {
    env: HANG,
    relay: { 'freeze-tests': [(w, p, n, v) => ({ ...v, final: false }), (w, p, n, v) => v] },
    before: { 'build-1': (w) => w.mode('check', 'hang-once') },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.loop.counts, { 'rejected-relay': 1, 'relay-retry': 1, hung: 1 }, 'the fault counts')
      ok(r.loop.faults.find((f) => f.kind === 'hung').at, 'the hung run has its stamps')
      ok(r.loop.minutes > 0, 'the minutes lost')
      eq(r.loop.agents, 2, 'the agents the faults cost')
      ok(r.loop.relays.includes('freeze-tests-relay-2'), "every relay's label")
      ok(/^loop: /.test(r.loop.summary) && r.loop.summary !== 'loop: clean', 'the summary')
    },
  },

  // 14. A hung check runs again once, under a label of its own, and costs no attempt.
  'hung-once': {
    env: HANG,
    before: { 'build-1': (w) => w.mode('check', 'hang-once') },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.attempts, 1, 'attempts')
      ok(w.labels().includes('check-build-1-rerun'), 'the check ran again')
      ok(r.timing.some((t) => t.verdict === 'hung'), 'the hung run is in the timing')
    },
  },

  // A check hung twice stops the build with the cause environment: no attempt, no fix round.
  'env-twice': {
    env: HANG,
    before: { 'build-1': (w) => w.mode('check', 'hang') },
    async test(w) {
      const r = await w.feat()
      status(r, 'escalate')
      eq(lastCause(r).cause, 'environment', 'the cause')
      ok(!w.labels().includes('build-2'), 'no other attempt')
      eq(r.attempts, 1, 'attempts')
    },
  },

  // Review's check hung twice (its own rerun): the build stops with the cause environment; feat adds no check.
  'review-env-twice': {
    env: HANG,
    relay: { 'tree-hash': 'dead' },
    before: { 'lens:correctness': (w) => w.mode('check', 'hang') },
    async test(w) {
      const r = await w.feat()
      status(r, 'escalate')
      eq(lastCause(r).cause, 'environment', 'the cause')
      ok(!fs.existsSync(path.join(w.repo, config.runDir('E01'), 'review-1-checks')), 'feat ran no checks of its own')
      ok(!w.labels().some((l) => /^fix-/.test(l)), 'no fix round')
      eq(w.runDirs('checks(-rerun)?', path.join(w.repo, config.runDir('E01'), 'review-1', 'runs')).length, 2, 'two full checks')
    },
  },

  // The fix round answers two of four kept findings: the other two are unfixed; at medium risk the build is done; at
  // high risk, whose threshold they meet, it stops.
  unfixed: {
    answers: {
      triage: (w) => triage(w, { triggers: [{ trigger: config.trigger, where: 'x' }] }),
      'lens:correctness': (w) => w.stamped({ findings: [finding('medium', 'F1')] }),
      'lens:docs': (w) => w.stamped({ findings: [finding('low', 'F2'), finding('low', 'F3')] }),
      'lens:security': (w) => w.stamped({ findings: [finding('medium', 'F4')] }),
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

  // One threshold: at low risk a high finding the last review keeps, with no round left, is below it: done, unfixed.
  'threshold-low': {
    risk: 'low',
    answers: {
      'lens:correctness': [(w) => w.stamped({ findings: [finding('critical', 'bad')] }), (w) => w.stamped({ findings: [finding('high', 'worse')] })],
      'fix-1-1': (w) => w.stamped({ answers: [{ id: 'F1', outcome: 'fixed', how: 'h' }], files: [config.code], objections: [] }),
    },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.unfixed.map((f) => f.severity), ['high'], 'the unfixed finding')
    },
  },

  // A review whose checks gave no result runs its checks alone again (never its lenses, never a fix round); its next
  // run stops the unsettled one first.
  'review-null-checks': {
    relay: { 'tree-hash': ['dead', 'dead', 'dead', (w, p, n, v) => v], checks: 'dead' },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(!w.labels().some((l) => /^fix-/.test(l)), 'no fix round')
      eq(w.labels().filter((l) => l === 'lens:correctness').length, 1, 'the lenses ran once')
      ok(fs.existsSync(path.join(w.repo, config.runDir('E01'), 'review-1-checks')), 'the checks ran again alone')
      ok(w.calls.find((c) => c.label === 'checks').prompt.includes('run.sh stop '), "review's next run stops the unsettled one first")
    },
  },

  // A comparison of the frozen tests that gives no result is the runner's failure: no attempt spent.
  'null-hashes': {
    answers: { 'build-1': (w) => objects(w) },
    relay: { 'objected-build-1': 'dead' },
    async test(w) {
      const r = await w.feat()
      status(r, 'escalate')
      ok(/could not be compared/.test(r.why), `the stop is the runner's: ${r.why}`)
      ok(!w.labels().includes('build-2'), 'no attempt spent')
    },
  },

  // A test command in a form the workflow does not run goes back to the author once.
  forms: {
    answers: { 'test-author-1': (w) => author(w, config.tests, [config.oddTest]), 'test-author-1-forms': (w) => author(w) },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(w.labels().includes('test-author-1-forms'), 'the author was asked again')
    },
  },

  // The done check reuses the last passing full check while the tree is unchanged, and runs every other form.
  'done-reuse': {
    answers: { triage: (w) => triage(w, { done_check: { holds: true, why: 'w', commands: [config.check, ...config.extraChecks] } }) },
    async test(w) {
      const r = await w.feat({ done_when: `${[config.check, ...config.extraChecks].map((c) => `\`${c}\``).join(' and ')} pass` })
      status(r, 'done')
      ok(r.doneCheck[0].reused === true, 'the full check was reused')
      eq(r.doneCheck.length, 1 + config.extraChecks.length, 'every done check command reported')
      ok(r.doneCheck.slice(1).every((x) => x.verdict === 'done' && x.exit === 0), 'the other forms ran and passed')
    },
  },

  // A check that fails through every attempt stops the build.
  'check-fails': {
    before: { 'build-1': (w) => w.mode('check', 'fail') },
    async test(w) {
      const r = await w.feat()
      status(r, 'escalate')
      eq(r.attempts, 3, 'attempts')
    },
  },

  // An upheld objection, end to end: the narrowed test's red run in a copy of the code before the build, the refreeze,
  // the touched-file check, then the build.
  'objection-upheld': {
    answers: upheld,
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(r.objections[0].narrowed, 'the narrowed tests are in the report')
      ok(w.labels().includes('red-narrow-build-1-1'), 'the narrowed tests ran red')
      ok(!r.leftovers || !r.leftovers.length, 'the copy of the code was removed')
    },
  },

  // The same in a checkout whose path holds + @ and ,: the commands run.
  'odd-path': {
    dirName: 'odd+path@x,y',
    answers: upheld,
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
    },
  },

  // A command the workflow will not give an agent (a # in the checkout's path) stops the build with the cause workflow,
  // a report and all.
  thrown: {
    dirName: 'odd#path',
    answers: upheld,
    async test(w) {
      const r = await w.feat()
      status(r, 'escalate')
      eq(lastCause(r).cause, 'workflow', 'the cause')
      ok('attempts' in r && Array.isArray(r.timing), 'the report has its attempts and timing')
    },
  },

  // A build that passed but left no change against HEAD (it committed its work) is the workflow's stop, never the code's.
  'empty-diff': {
    answers: {
      'build-1': (w) => {
        const b = builds(w)
        git(w.repo, 'add', '-A')
        git(w.repo, 'commit', '-q', '-m', 'committed by the builder')
        return b
      },
    },
    async test(w) {
      const r = await w.feat()
      status(r, 'escalate')
      eq(lastCause(r).cause, 'workflow', 'the cause')
      ok(/no change/.test(r.why), `the why: ${r.why}`)
    },
  },

  // A driver that starts late is waited on: nothing moved aside or started twice.
  'late-start': {
    env: { LOOP_RUN_START_DELAY: '2', LOOP_RUN_START_WAIT: '5' },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      eq(r.attempts, 1, 'attempts')
      ok(w.relays.some((x) => /still starting/.test(x.started.text)), 'a start said it was still starting')
      eq(stale(w), [], 'no folder moved aside')
    },
  },

  // A driver that died before it started is no run forever: past the deadline the poll is final, the next relay's start
  // moves the folder aside and starts again.
  'die-once': {
    env: { LOOP_RUN_START_DEADLINE: '3', LOOP_RUN_START_WAIT: '5', LOOP_RUN_WAIT: '2' },
    async test(w) {
      w.env.LOOP_RUN_DIE_ONCE = path.join(w.dir, 'died')
      const r = await w.feat()
      status(r, 'done')
      ok(w.labels().includes('loop-relay-2'), 'another relay started the run again')
      eq(stale(w).length, 1, 'the dead start was moved aside')
    },
  },

  // A run that edits the loop's own files mid-run does not load them: feat and review run from the run's copy.
  'frozen-loop': {
    answers: {
      'build-1': (w) => {
        w.write(`${config.workflowDir}/${config.scripts.review}`, "throw new Error('review.js edited mid-run')\n")
        w.write(`${config.workflowDir}/run.sh`, '#!/usr/bin/env bash\nexit 3\n', 0o755)
        return builds(w)
      },
    },
    async test(w) {
      const r = await w.feat()
      status(r, 'done')
      ok(w.loaded.some((f) => f.includes('/loop/')), 'review ran from the copy')
    },
  },

  // Another project's config (a pytest-like red rule, a CPU source of its own) runs the same core: red by its rule, and
  // a silent check whose CPU source moves is not hung.
  'alt-config': {
    configFile: 'config.alt.js',
    env: { ...HANG, ...config.altEnv },
    before: { 'build-1': (w) => w.mode('check', 'sleep8') },
    async test(w) {
      w.write(`${config.workflowDir}/config.alt.js`, `export const meta = { name: 'alt:config', description: 'another project' }\nreturn ${JSON.stringify(config.altProject)}\n`)
      const r = await w.feat()
      status(r, 'done')
      eq(relayOf(w, 'red-test-author-1')[0].result.runs.map((x) => x[6]), ['red', 'red'], 'red by the pytest-like rule')
      eq(r.checkRuns[0].verdict, 'done', 'the silent check, its CPU source moving, is not hung')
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
