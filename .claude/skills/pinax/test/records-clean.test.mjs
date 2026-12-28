// The build loop's offline tests of what a record it writes holds (EP16's AC115a, AC115c): no path under a home
// directory, no person's name and no host name, wherever it stood, what the measures compare by kept; and a record that
// still holds one, an email address or a key never pushed. `scripts/dev test
// .claude/skills/pinax/test/records-clean.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, atBase, proposer, assessed, reportOf, request, toolResult, usage, world } from './harness.mjs'
import { wholeGate } from './harness-next.mjs'
import { HARDWARE, HOST, cloneOf, editKept, HARDWARE_FIELDS, HARDWARE_WORDS, eventsOf, holdsName, keptIn, machineOf, onBranch, onMachine, person, reportsOn, retrosOn, sharedOf } from './harness-records.mjs'

const HOME_PATH = /(?:^|[^\w.])(?:\/(?:[^\s/"]+\/)*(?:home|Users)\/|~[\w.-]*\/)/
const clean = (text, what) => {
  assert.deepEqual(holdsName(text, 'ada', 'byron', 'abyron7', 'david', 'zelda'), [], `${what} holds no person's name: ${text}`)
  assert.deepEqual(holdsName(text, HOST.replace(/[.]/g, '\\.')), [], `${what} holds no host name`)
  assert.doesNotMatch(text, HOME_PATH, `${what} holds no path under a home directory`)
}
const PROSE = 'scripts/check.d/prose'
const suiteOf = (r) => r?.suite?.[r.suite.length - 1] || {}
// A run of ST01 reported as it stands, its events a build's.
const reported = (w, events = {}, story = 'ST01') => {
  eventsOf(w, story, events)
  const done = w.loop('report', '--story', story, '--status', 'stopped')
  assert.equal(done.status, 0, done.out + done.err)
  return done
}

test("ac115a: a build's records that hold home paths, persons' names and the host name give a report free of them, wherever each stood", () => {
  const w = world('clean-report', {
    story: {
      risk_reason: `Byron asked for it, as ADA did (ada's note, byron_notes, abyron7's shell); Adaptive steps stay; David and Zelda decided; see ${HOST}`,
      size_reason: 'one file, /home/ada/notes/plan.md, and /Users/ada/Library/x, ~/notes/b.md or file:///var/home/byron/c; crates/pinax-kernel/src/lib.rs stays',
    },
  })
  // The names the prose check refuses, as the checkout's own check has them, and one its list gains.
  const prose = fs.readFileSync(path.join(CHECKOUT, 'scripts/check.d/prose'), 'utf8')
  const more = prose.replace(/^( *'\\b)David(\\b\|a person.*)$/m, '$1David$2\n$1Zelda$2')
  assert.ok(more.includes('Zelda'), "the prose check's list of names")
  atBase(w, { [PROSE]: more })
  // An identity git's config gives, and an account that is no word of it.
  person(w, 'Ada Byron', 'abyron7', { config: true })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const at = (s) => new Date(Date.now() + 60000 + s * 1000).toISOString()
  w.transcript([request('m1', at(0), usage(1000, 10, 10), [{ type: 'tool_use', id: 't1', name: 'mcp__byron__list', input: {} }]), toolResult('t1', at(1), 'x'.repeat(200)), request('m2', at(2), usage(2000, 10, 10))])
  reported(w, { whys: [`the launcher could not run: ${w.work}/scripts/dev: no such file on ${HOST.toUpperCase()}`] })
  const texts = { 'the report in the records': fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'), 'the clone\'s copy': JSON.stringify(keptIn(w, 'ST01--session-1')), 'the record on the branch': onBranch(w).text }
  for (const [what, text] of Object.entries(texts)) clean(text, what)
  assert.doesNotMatch(texts['the record on the branch'], /example\.invalid/, "nor does its commit give the identity's address")
  const r = JSON.parse(texts['the report in the records'])
  // What is no name, path or host stays as it was written.
  assert.match(r.forecast.risk.predicted.reason, /asked for it, as .* did .*; Adaptive steps stay; .* and .* decided; see /)
  assert.match(r.forecast.size.reason, /^one file, .*crates\/pinax-kernel\/src\/lib\.rs stays$/)
  assert.equal(Object.keys(r.usage.roles.builder.tools).length, 1, 'a tool named for a person still counts')
  assert.equal(r.usage.roles.builder.requests, 2)
  assert.equal(r.loop.faults.length, 1)
  assert.match(r.loop.faults[0].why, /^the launcher could not run: .*no such file on /)
  assert.deepEqual(suiteOf(r).phases, [{ name: 'tests', seconds: 10, cpu: 10 }])
})

test("ac115a: a path under the machine's own home is cleaned wherever that home is, and one under root's", () => {
  const w = world('clean-elsewhere', { story: { risk_reason: 'it reads /data/people/x/notes/plan.md and /root/plan.md; docs/home/plan.md and crates/x/src/root.rs stay' } })
  w.env.HOME = '/data/people/x'
  person(w, 'Quillon Mary Alice Nora Robert', 'quillon')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  // As a program's output has them: after a colour, after a newline written out, after an option, from a folder below.
  const quoted = ['\u001b[31m/home/zoe/a\u001b[0m end', '\u001b[1mQuillon end', '\\u001b[1mQuillon end', 'failed\\n/home/zoe/a end', 'failed\\nQuillon end', '../../home/zoe/a end', '-isystem/home/zoe/a end', '-isystem/data/people/x/a end', 'at%2FQuillon end', 'C:\\Users\\zoe\\a end', '\\/home\\/zoe\\/a end', 'at=%2Fhome%2Fzoe%2Fa end', '\\u002fhome\\u002fzoe end', '/home//zoe/a end', '/HOME/zoe/a end',
    // A bracket and a backslash that only look like an escape's start, and the escapes an address or a string writes.
    '[mary] end', '[Mary](x) end', 'CORP\\alice end', 'C:\\Users\\alice\\a end', 'C:\\\\Users\\\\Robert\\\\a end', '\\\\nora\\share end', 'at\\u002falice end', 'file%3A%2F%2F%2Fhome%2Fzoe%2Fa end', 'cwd%3D%2Fhome%2Fzoe%2Fa end', '\\x2fhome\\x2fzoe end', '%252Fhome%252Fzoe end', 'at%2Fdata%2Fpeople%2Fx%2Fa end',
    // A path where a secret could stand.
    'bad session token /home/zoe/projects/tool/auth end']
  reported(w, { whys: quoted })
  const whys = keptIn(w, 'ST01--session-1').loop.faults.map((f) => f.why)
  assert.equal(whys.length, quoted.length)
  for (const why of whys) assert.match(why, /^(?!.*(?:zoe|quillon|people|mary|alice|nora|robert)).* end$/is)
  const { reason } = keptIn(w, 'ST01--session-1').forecast.risk.predicted
  assert.match(reason, /^it reads .* and .*; docs\/home\/plan\.md and crates\/x\/src\/root\.rs stay$/)
  assert.doesNotMatch(reason, /people|notes|(?<!src)\/root|^it reads [^;]*plan\.md/)
})

test("ac115a: a person whose name is one of the loop's own words leaves what the measures read as it was", () => {
  const w = world('clean-own-words', { story: { size: 'M', size_reason: 'the builder asked for it' } })
  person(w, 'Builder Claude M High', 'builder')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const at = (s) => new Date(Date.now() + 60000 + s * 1000).toISOString()
  w.transcript([request('m1', at(0), usage(1000, 10, 10)), request('m2', at(2), usage(2000, 10, 10))])
  reported(w)
  const r = keptIn(w, 'ST01--session-1')
  assert.equal(r.usage.roles.builder?.requests, 2, `the role is still the builder's: ${Object.keys(r.usage.roles)}`)
  assert.equal(r.usage.agents[0].role, 'builder')
  assert.equal(r.forecast.size.declared, 'M')
  assert.ok(r.models.builder.model && r.models.builder.effort)
  assert.match(JSON.stringify(r.usage.roles.builder.ran), /"claude-opus-[\d-]+"/, 'a model is no person')
  assert.deepEqual(holdsName(r.forecast.size.reason, 'builder'), [], 'in a sentence it is a name')
})

test("ac115a: a retro's entry holds no home path, person's name or host name", () => {
  const w = world('clean-retro')
  person(w, 'Ada Byron', 'abyron7')
  const done = w.loop('retro', 'record', proposer(w, 'p1', [assessed('A thing', ['scripts/dev'])], { none: `Byron (abyron7) measured it on ${HOST}, /home/ada/tally.json: no suite grew` }))
  assert.equal(done.status, 0, done.out + done.err)
  const kept = fs.readFileSync(path.join(sharedOf(w), 'retros.jsonl'), 'utf8')
  clean(kept, "the retros' log")
  assert.match(JSON.parse(kept).test_speed.none, /measured it on .*: no suite grew$/)
  clean(onBranch(w).text, 'the entry on the branch')
  assert.equal(retrosOn(w).length, 1)
})

test('ac115a: a machine and a checkout keep one identity from run to run, and two machines whose checkouts have one name are two', () => {
  const w = world('clean-identity')
  const seen = (c) => {
    reported(c)
    const { machine, checkout } = suiteOf(keptIn(c, `ST01--${c.env.CLAUDE_CODE_SESSION_ID}`))
    assert.ok(machine?.id && checkout, `the check's machine and checkout are kept: ${JSON.stringify({ machine, checkout })}`)
    assert.deepEqual([machine.os, machine.cores, machine.kind], ['linux', 8, 'linux x64, 8 cores'], 'the rest of the machine as it was measured')
    return { machine: machine.id, checkout }
  }
  const first = seen(w)
  assert.notEqual(first.machine, HOST)
  assert.ok(!first.checkout.includes('/'), `a checkout's identity is no path: ${first.checkout}`)
  assert.deepEqual(seen(w), first, 'the same machine and checkout from run to run')
  // Another checkout of the same name on this machine: the machine's identity, a checkout of its own.
  const beside = seen(cloneOf(w, 'beside', { home: w.env.HOME }))
  assert.equal(beside.machine, first.machine)
  assert.notEqual(beside.checkout, first.checkout)
  // Another machine, its checkout of the same name at the same path; then this one again.
  const { HOME, XDG_STATE_HOME } = w.env
  onMachine(w, 'far')
  const far = seen(w)
  assert.notEqual(far.machine, first.machine)
  assert.ok(![first.checkout, beside.checkout].includes(far.checkout), 'one path on two machines is two checkouts')
  Object.assign(w.env, { HOME, XDG_STATE_HOME })
  assert.deepEqual(seen(w), first)
})

test('ac115a: a full check is set against a kept one of this machine, and never one of another machine whose checkout has the same name', () => {
  const w = world('clean-compared', { at: 'gated' })
  // The check's phases as it writes them: warm, compiling a crate of the workspace.
  fs.writeFileSync(path.join(w.fake, 'check-junit', 'phases.tsv'), 'clippy\t1\t11\t20\t0\t1\ntests\t11\t30\t40\n')
  fs.writeFileSync(path.join(w.fake, 'check-junit', 'machine.json'), JSON.stringify(machineOf(HOST)))
  // ST00 landed from this checkout as the machine the clone is on now measured it, its record kept in the clone alone.
  const landed = (power = HARDWARE.power) => {
    reported(w, { suite: { machine: machineOf(HOST, { power }), phases: [{ name: 'clippy', seconds: 10, cpu: 20 }, { name: 'tests', seconds: 19, cpu: 40 }], crates: { clippy: 1 } } }, 'ST00')
    editKept(w, 'ST00--session-1', (r) => Object.assign(r, { status: 'landed', head: w.sh(['git', 'rev-parse', 'origin/main']) }))
    fs.rmSync(path.join(w.work, 'tmp', 'loop', 'ST00'), { recursive: true })
    const { checkout } = suiteOf(keptIn(w, 'ST00--session-1'))
    assert.ok(typeof checkout === 'string' && !checkout.includes('/'), `its checkout is no path: ${checkout}`)
  }
  const against = () => {
    const done = wholeGate(w)
    assert.equal(done.status, 0, done.out + done.err)
    const tree = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
    return JSON.parse(fs.readFileSync(path.join(w.records, `gate-${tree}.json`), 'utf8')).suite.against
  }
  // Another machine measured it, at the same path; then this one did.
  const { HOME, XDG_STATE_HOME } = w.env
  onMachine(w, 'far')
  landed()
  Object.assign(w.env, { HOME, XDG_STATE_HOME })
  assert.equal(against(), null, "another machine's check is set against nothing")
  // ac181b: this machine's, in another power state, as the clone keeps it.
  landed({ ...HARDWARE.power, governor: 'performance' })
  assert.equal(against(), null, "another state's check is set against nothing")
  landed()
  assert.equal(against(), 'ST00', "this machine's own is")
})

test("ac116a: a report holds no processor model, power state or clock, as a field or in a sentence, and keeps the system, the cores and the load", () => {
  const w = world('clean-hardware')
  const said = {
    'measured on lane (AMD Ryzen AI 9 HX 999 w/ Radeon 999M, 12 cores), 12 tests': /^measured on lane \(.*, 12 cores\), 12 tests$/,
    'on a Ryzen 7 5800X 8 cores, governor powersave, profile low-power, at 3210 MHz end': /^on a .* 8 cores, .*, .*, at .* end$/,
    'an Intel(R) Xeon(R) 6975P-C at 2.4GHz, a load of 3.5, its governor: performance, a balanced power profile end': /^an .* at .*, a load of 3\.5, .*, .* end$/,
    'the runner had an AMD EPYC 7763 64-Core Processor and schedutil end': /^the runner had an .* and .* end$/,
    'an Apple M3 Pro, 12 cores, and the Zarquon 9000 of its own end': /^an .*, 12 cores, and the .* of its own end$/,
    'a Zarquon, part of its own, 24 cores end': /^a (?!Zarquon).*, part of its own, 24 cores end$/,
    'on an Intel(R) Core(TM) i7-12700H and a Neoverse-N1, then a Cortex-A76 end': /^on an .* and a .*, then a .* end$/,
    'the governor is ondemand, or a conservative governor; platform profile: balanced-performance, or the quiet profile end': /^the .*, or a .*; .*, or the .* end$/,
    // The unit first, a file of the system's, short names, other separators.
    'read "clock_mhz": 3210, CPU max MHz:      4321.0000, cpu MHz\t\t: 3123.4, then 3210000 kHz, 12 cores end': /^read .*, .*, .*, then .*, 12 cores end$/,
    'an i7-12700H, an M3 Pro, 12 cores, and ryzen_9_7950x end': /^an .*, an .*, 12 cores, and [^\d]* end$/,
    'an i7-1165G7, an i7-1068NG7, an i7-860, an i3-N305, or an i7-7Y75 end': /^an <[^\d]*>, an <[^\d]*>, an <[^\d]*>, an <[^\d]*>, or an <[^\d]*> end$/,
    'left on powersave, then low-power, then schedutil end': /^left on <[^>]*>, then <[^>]*>, then <[^>]*> end$/,
    'the low power profile, or profile: power saver end': /^the .*, or .* end$/,
    // A path or a host that holds a processor's name is taken out whole.
    'in /home/alice/cortex-tools/client-acme/plan.md and /home/xeon/project/x end': /^in <home path> and <home path> end$/,
    'seen on ryzen-atlas end': /^seen on <host> end$/,
    // What only looks like one stays.
    'the performance of a balanced tree: core count 24, 902.7 CPU s, quiet runs, a conservative count, the epic index end': /^the performance of a balanced tree: core count 24, 902\.7 CPU s, quiet runs, a conservative count, the epic index end$/,
  }
  // CI's jobs name the runner each ran on.
  fs.mkdirSync(w.records, { recursive: true })
  const runner = machineOf('runner-1', { cpu: 'Intel(R) Xeon(R) 6975P-C', power: { governor: null, profile: null }, clock_mhz: null, cores: 4 })
  fs.writeFileSync(path.join(w.records, 'ci.json'), JSON.stringify({ head: 'a'.repeat(40), runs: [{ name: 'CI', conclusion: 'success', wall_seconds: 9, jobs: [{ name: 'check', wall_seconds: 9, runner: 'linux x64, 4 cores', machine: runner }] }] }))
  reported(w, { whys: Object.keys(said), suite: { machine: machineOf('ryzen-atlas', { cpu: 'Zarquon 9000' }) } })
  const r = keptIn(w, 'ST01--session-1')
  Object.values(said).forEach((want, i) => assert.match(r.loop.faults[i].why, want))
  const kept = JSON.stringify({ ...r, loop: { ...r.loop, faults: r.loop.faults.slice(0, -1) } })
  for (const [what, text] of Object.entries({ 'the report in the records': fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'), 'the record on the branch': onBranch(w).text })) assert.doesNotMatch(text, HARDWARE_FIELDS, what)
  assert.doesNotMatch(kept, HARDWARE_WORDS)
  assert.doesNotMatch(kept, /\bquiet profile/)
  const measured = ({ os, arch, cores, kind, load }) => ({ os, arch, cores, kind, load })
  const want = { os: 'linux', arch: 'x64', cores: 12, kind: 'linux x64, 12 cores', load: 3.5 }
  assert.deepEqual(measured(suiteOf(r).machine), want)
  assert.deepEqual(measured(r.ci.runs[0].jobs[0].machine), { ...want, cores: 4 })
  assert.equal(reportsOn(w).length, 1, 'it is on the branch')
})

test('AC210g: a random name that only holds a processor\'s number among its letters and digits names no machine, and the number by itself does', () => {
  const w = world('clean-random-name')
  const id = 'machine-0127763456789abc'
  reported(w, { suite: { machine: machineOf(id) } })
  const { text } = onBranch(w)
  assert.ok(text.includes(id), 'its record holds the name')
  assert.doesNotMatch(text, HARDWARE_WORDS)
  for (const name of ['power-7763456789abcdef', 'published-a6975Pq', 'Zk999Mq', 'b7950x0', 'power-0123456789ab7763', 'published-Zk999M']) assert.doesNotMatch(name, HARDWARE_WORDS)
  for (const said of ['a 7763', '"7763"', 'a 6975P-C, 4 cores', 'its 999M', 'ryz_9_7950x']) assert.match(said, HARDWARE_WORDS)
})

test('ac181b: a published record tells a power state apart by an identity of the machine that measured it, and never names it', () => {
  const w = world('clean-state')
  // What the published record adds to a machine whose state is not known, for a check run in this state.
  const seen = (power) => {
    reported(w, { suite: { machine: machineOf(HOST, { power, speed: undefined }) } })
    const { text } = onBranch(w)
    assert.doesNotMatch(text, HARDWARE_WORDS)
    assert.doesNotMatch(text, HARDWARE_FIELDS)
    const [record] = reportsOn(w)
    assert.deepEqual(suiteOf(record).machine, suiteOf(keptIn(w, 'ST01--session-1')).machine, 'the clone keeps it as it is published')
    return suiteOf(record).machine
  }
  const STATES = [{ governor: 'schedutil', profile: 'cool' }, { governor: 'powersave', profile: 'cool' }, { governor: 'schedutil', profile: 'balanced' }, { governor: 'schedutil', profile: null }, { governor: null, profile: 'schedutil' }]
  const unread = seen({ governor: null, profile: null })
  const identities = STATES.map((power) => {
    const machine = seen(power)
    const added = Object.keys(machine).filter((k) => !(k in unread))
    assert.equal(added.length, 1, `one field more than a machine whose state is not known: ${added}`)
    assert.deepEqual({ ...machine, [added[0]]: undefined }, { ...unread, [added[0]]: undefined })
    return machine[added[0]]
  })
  assert.equal(new Set(identities).size, STATES.length, `each state has its own: ${identities}`)
  for (const id of identities) assert.match(id, /[0-9a-f]{16}$/)
  const field = Object.keys(seen(STATES[0])).find((k) => !(k in unread))
  assert.equal(seen(STATES[0])[field], identities[0], 'the same from run to run')
  // The same state on another machine is another identity: whoever knows one machine's state learns no other's.
  onMachine(w, 'far')
  assert.ok(!identities.includes(seen(STATES[0])[field]))
})

test("ac181b: a power state's identity cannot be made from what is published: the same published machine in the same state has another under another secret", () => {
  const w = world('clean-state-secret')
  // A machine its record already names by an identity, which is published as it stands whatever secret reads it.
  const seen = () => {
    reported(w, { suite: { machine: machineOf('machine-0123456789abcdef', { speed: undefined }) } })
    return suiteOf(reportsOn(w)[0]).machine
  }
  const here = seen()
  onMachine(w, 'far')
  const far = seen()
  assert.equal(here.id, far.id)
  const field = Object.keys(here).find((k) => k !== 'id' && /[0-9a-f]{16}$/.test(here[k]))
  assert.ok(field && far[field], JSON.stringify([here, far]))
  assert.notEqual(here[field], far[field])
})

test("ac181b: two machines that keep one secret, in the same state, have an identity of it each", () => {
  const w = world('clean-state-others')
  const field = (machine) => {
    reported(w, { suite: { machine } })
    return suiteOf(keptIn(w, 'ST01--session-1')).machine
  }
  const [here, there] = [field(machineOf(HOST)), field(machineOf('another-host'))]
  assert.notEqual(here.id, there.id)
  const values = (m) => Object.values(m).filter((x) => typeof x === 'string' && /[0-9a-f]{16}$/.test(x))
  assert.equal(values(here).length, 2, 'the machine and its state')
  assert.deepEqual(values(here).filter((x) => values(there).includes(x)), [])
})

test("ac116a: a retro's entry holds none of them either", () => {
  const w = world('clean-hardware-retro')
  const done = w.loop('retro', 'record', proposer(w, 'p1', [assessed('A thing', ['scripts/dev'])], { none: 'on the AMD Ryzen AI 9 HX 999, 12 cores, at 3210 MHz with the governor powersave: no suite grew' }))
  assert.equal(done.status, 0, done.out + done.err)
  const [entry] = retrosOn(w)
  assert.match(entry.test_speed.none, /^on the .*, 12 cores, at .*: no suite grew$/)
  for (const text of [JSON.stringify(entry), fs.readFileSync(path.join(sharedOf(w), 'retros.jsonl'), 'utf8')]) assert.doesNotMatch(text, HARDWARE_WORDS)
})

// A key of each kind, written in pieces so no scanner takes this file for one that leaks it.
const KEYS = {
  'an email address': 'someone.else@example.org',
  'an address of other letters': 'jos\u00e9@example.org',
  'an address in a longer word': 'someone.else@example.org-owned',
  'an address before an underscore': 'someone.else@example.org_x',
  'an address at a host of git': 'git@example.org',
  'an address in an address': 'user=someone.else%40example.org',
  'an address with its sign written out': 'someone.else\\u0040example.org',
  'an AWS secret in a string': `aws_secret_access_key\\": \\"${'wJalrXUtnFEMI/K7'.repeat(2)}`,
  'an AWS secret as its own JSON writes it': `"SecretAccessKey": "${'wJalrXUtnFEMI/K7'.repeat(2)}"`,
  'an AWS session token': `"SessionToken": "${'IQoJb3JpZ2lu/A1'.repeat(6)}"`,
  'a private key': `-----BEGIN OPENSSH ${'PRIVATE'} KEY-----`,
  'a private key with no kind': `-----BEGIN ${'PRIVATE'} KEY-----`,
  'a PGP private key': `-----BEGIN PGP ${'PRIVATE'} KEY BLOCK-----`,
  'a GitHub token': `ghp_${'a1B2'.repeat(9)}`,
  'a GitHub app token': `ghs_${'a1B2'.repeat(9)}`,
  'a GitHub OAuth token': `gho_${'a1B2'.repeat(9)}`,
  'a GitHub token after a newline written out': `\\nghp_${'a1B2'.repeat(9)}`,
  'a GitHub token after an underscore': `token_ghp_${'a1B2'.repeat(9)}`,
  'a fine-grained GitHub token': `github_pat_${'11ABCDEFG0'}${'aB3_'.repeat(12)}`,
  'an Anthropic key': `sk-ant-${'api03'}-${'Ab1-'.repeat(20)}AA`,
  'an AWS key': `AKIA${'ABCDEFGHIJKLMNOP'}`,
  'a temporary AWS key': `ASIA${'ABCDEFGHIJKLMNOP'}`,
  'a Cachix token': `eyJ${'hbGciOiJIUzI1NiJ9'}.eyJ${'qdGkiOiJhYmMtZGVmIiwic2NvcGVzIjoiY2FjaGUifQ'}.${'aB3-'.repeat(10)}`,
}

test('ac115c: a record that holds an email address or a key is never pushed: the loop names the record and each field, never the value, and the step succeeds', () => {
  const w = world('refused-keys')
  const kinds = Object.keys(KEYS)
  const done = reported(w, { whys: kinds.map((k) => `the step failed with ${KEYS[k]} in its words`) })
  const said = done.out + done.err
  assert.match(said, /ST01--session-1/, `the record is named: ${said}`)
  kinds.forEach((k, i) => {
    assert.ok(said.includes(`loop.faults[${i}].why`), `the field that holds ${k} is named: ${said}`)
    assert.ok(!said.includes(KEYS[k]), `never the value: ${said}`)
  })
  assert.deepEqual(reportsOn(w), [], 'it is not on the branch')
  assert.ok(keptIn(w, 'ST01--session-1'), 'it stays in the clone')
})

test("ac115c: a retro's entry that holds one is refused and named as a report is, the retro still counted in its clone", () => {
  const w = world('refused-retro')
  const landedAt = '2026-12-01T10:00:00Z'
  w.report('ST09', reportOf('ST09', { dollars: 1, start: landedAt, end: landedAt, at: landedAt }))
  const key = KEYS['a GitHub token']
  const done = w.loop('retro', 'record', proposer(w, 'p1', [assessed('A thing', ['scripts/dev'])], { none: `no suite grew, says ${KEYS['an email address']} with ${key}` }))
  assert.equal(done.status, 0, done.out + done.err)
  const said = done.out + done.err
  assert.ok(said.includes('test_speed.none'), `the field is named: ${said}`)
  assert.match(said, /retro/)
  assert.ok(!said.includes(key) && !said.includes(KEYS['an email address']), `never the value: ${said}`)
  assert.equal(retrosOn(w).length, 0)
  assert.equal(JSON.parse(w.loop('tally', '--json').out).retro.landed_since, 0, 'the retro is counted where it was held')
  // The next push names it again and carries what is clean.
  const next = reported(w)
  assert.ok((next.out + next.err).includes('test_speed.none'))
  assert.deepEqual([reportsOn(w).length, retrosOn(w).length], [1, 0])
})

test("ac115c: a refused record stays counted in the clone and is named at each push until it is clean, and the clean ones beside it are pushed", () => {
  const w = world('refused-named')
  const url = w.sh(['git', 'remote', 'get-url', 'origin'])
  // Two runs wait, origin out of reach; then the first's kept record comes to hold what the cleaning never saw.
  w.sh(['git', 'remote', 'set-url', 'origin', path.join(path.dirname(w.work), 'nowhere.git')])
  const counted = (r) => Object.assign(r, { ...reportOf(r.story, { at: r.at, start: r.span.start || r.at, end: r.span.end }), suite: r.suite })
  reported(w, {}, 'ST01')
  reported(w, {}, 'ST02')
  editKept(w, 'ST01--session-1', (r) => {
    counted(r)
    r.notes = { host: `seen on ${HOST}`, people: ['none', 'Grace saw it', 'as gh0pper did'], where: '/home/grace/x' }
  })
  fs.rmSync(path.join(w.work, 'tmp', 'loop', 'ST01'), { recursive: true })
  person(w, 'Grace Hopper', 'gh0pper', { config: true })
  w.sh(['git', 'remote', 'set-url', 'origin', url])
  const pushed = () => reportsOn(w).map((r) => r.story).sort()
  const named = (said) => {
    assert.match(said, /ST01--session-1/)
    for (const field of ['notes.host', 'notes.people[1]', 'notes.people[2]', 'notes.where']) assert.ok(said.includes(field), `${field} is named: ${said}`)
    assert.ok(!said.includes(HOST) && !/grace|gh0pper/i.test(said.replaceAll(w.work, '')), `never the value: ${said}`)
  }
  const third = reported(w, {}, 'ST03')
  named(third.out + third.err)
  assert.deepEqual(pushed(), ['ST02', 'ST03'], 'the clean records waiting beside it are pushed')
  const tally = w.loop('tally', '--json')
  assert.equal(JSON.parse(tally.out).landed, 1, 'the refused run is counted in its clone')
  const again = reported(w, {}, 'ST04')
  named(again.out + again.err)
  // Clean, it goes with the next.
  editKept(w, 'ST01--session-1', (r) => delete r.notes)
  const last = reported(w, {}, 'ST05')
  assert.doesNotMatch(last.out + last.err, /notes\.|waits/)
  assert.deepEqual(pushed(), ['ST01', 'ST02', 'ST03', 'ST04', 'ST05'])
})
