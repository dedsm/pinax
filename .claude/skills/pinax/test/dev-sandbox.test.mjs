// The build loop's offline tests of the sandbox scripts/dev runs everything in, on every Linux machine alike (ST154): the
// desk's and CI's, what it shows of the machine and of the caller's variables, and what happens where it cannot start.
// Driven with a stand-in cargo and bwrap in planted trees (what a test sees from inside is tests/tests/sandbox.rs's).
// `scripts/dev test .claude/skills/pinax/test/dev-sandbox.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT } from './harness.mjs'
import { changeTree, envOf, GIT_ENV, lines } from './harness-check.mjs'
import { code, jobsOf, stepsOf, workflowText } from './harness-workflow.mjs'

const run = (t, args, extra = {}) => {
  for (const f of ['bwrap-calls', 'cargo-calls', 'ran', 'checks']) fs.rmSync(path.join(t.dir, f), { force: true })
  const env = envOf(t.dir, { ...GIT_ENV, PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CARGO_HOME: path.join(t.dir, 'cargo-home'), ...extra })
  for (const [name, value] of Object.entries(env)) if (value === null) delete env[name]
  const done = spawnSync('scripts/dev', args, { cwd: t.work, env, encoding: 'utf8', timeout: 60000 })
  return { status: done.status, all: `${done.stdout}${done.stderr}`, sandboxes: lines(t.dir, 'bwrap-calls'), cargo: lines(t.dir, 'cargo-calls').filter((c) => !/^fetch\b/.test(c)), ran: lines(t.dir, 'ran'), checks: lines(t.dir, 'checks') }
}
const EACH = { "with CI's variable set": { CI: 'true' }, 'without it': { CI: null } }

test("ac154b: scripts/dev runs in the sandbox with CI's variable set as without it, with no network, and gives it none of the job's variables but those the check reads", () => {
  const t = changeTree('sandbox-everywhere')
  const told = {}
  for (const [when, ci] of Object.entries(EACH)) {
    const done = run(t, ['check'], { ...ci, GITHUB_TOKEN: 'a-token', RUNNER_TEMP: '/runner', GITHUB_ACTIONS: 'true', RUST_LOG: 'debug', CARGO_INCREMENTAL: '0', CARGO_REGISTRY_TOKEN: 'a-token' })
    assert.equal(done.status, 0, `${when}: ${done.all}`)
    assert.ok(done.sandboxes.length > 0, `${when}: it runs in the sandbox`)
    assert.ok(done.ran.length > 0 && done.checks.length > 0, `${when}: the tests and the checks run`)
    const [options] = done.sandboxes
    assert.match(options, /--unshare-all/, `${when}: no network`)
    assert.doesNotMatch(options, /--share-net/, when)
    assert.match(options, /--clearenv/, `${when}: every variable of the caller's is cleared`)
    const given = [...options.matchAll(/--setenv (\S+)/g)].map((m) => m[1])
    for (const name of ['GITHUB_TOKEN', 'RUNNER_TEMP', 'GITHUB_ACTIONS', 'CARGO_REGISTRY_TOKEN', 'CI', 'D']) assert.ok(!given.includes(name), `${when}: ${name} is the job's: ${given}`)
    for (const name of ['PATH', 'HOME', 'RUST_LOG', 'CARGO_INCREMENTAL', 'PINAX_DEV_SHELL']) assert.ok(given.includes(name), `${when}: ${name} is read: ${given}`)
    told[when] = options
  }
  const [set, unset] = Object.values(told)
  assert.equal(set, unset, 'the same sandbox, to the option')
})

test('ac154b: where the sandbox cannot start, with CI\'s variable set or without it, scripts/dev fails, says why and runs nothing outside it', () => {
  const t = changeTree('sandbox-cannot-start')
  const refused = (why, args, ci) => {
    const done = run(t, args, ci)
    assert.notEqual(done.status, 0, `${why}: ${done.all}`)
    assert.deepEqual([done.cargo, done.ran, done.checks], [[], [], []], `${why}: nothing is run outside it`)
    assert.match(done.all, /the sandbox cannot start/, why)
    return done.all
  }
  fs.writeFileSync(path.join(t.dir, 'bwrap-fails'), '')
  for (const [when, ci] of Object.entries(EACH)) {
    for (const args of [['check'], ['test', 'crates/pinax-kernel'], ['cargo', 'build']]) {
      assert.match(refused(`${when}, ${args}`, args, ci), /bwrap: setting up uid map: Permission denied/, `${when}: the reason it gives`)
    }
  }
  fs.rmSync(path.join(t.dir, 'bwrap-fails'))
  // No bwrap at all: a PATH that holds every program of this one's but that.
  fs.rmSync(path.join(t.work, 'bin/bwrap'))
  const without = path.join(t.dir, 'without')
  fs.mkdirSync(without)
  for (const folder of process.env.PATH.split(':')) {
    for (const name of fs.existsSync(folder) ? fs.readdirSync(folder) : []) {
      if (name !== 'bwrap' && !fs.existsSync(path.join(without, name))) fs.rmSync(path.join(without, name), { force: true }), fs.symlinkSync(path.join(folder, name), path.join(without, name))
    }
  }
  for (const [when, ci] of Object.entries(EACH)) refused(`no bwrap, ${when}`, ['check'], { ...ci, PATH: `${path.join(t.work, 'bin')}:${without}` })
})

test("ac154c: the sandbox shows of the machine's own settings the files of a short list alone, the same on every machine", () => {
  const t = changeTree('sandbox-shows')
  const [given] = run(t, ['check'], { CI: null }).sandboxes
  assert.ok(given, 'it runs in the sandbox')
  const options = given.replace(/--setenv \S+ .*?(?= --)/g, '')
  const shown = [...options.matchAll(/--(?:dev-|ro-)?bind(?:-try|-data)? (\S+) (\S+)/g)].map((m) => m[2])
  const crates = ['registry', 'git'].map((c) => path.join(t.dir, 'cargo-home', c))
  const cargo = shown.filter((p) => path.join(t.dir, 'cargo-home', 'x').startsWith(p) || p.startsWith(path.join(t.dir, 'cargo-home')))
  assert.deepEqual(cargo.sort(), crates.sort(), "of the cargo home its crates alone: never the person's config.toml, nor their tokens")
  const own = shown.filter((p) => !p.startsWith('/nix/store') && !p.startsWith(t.dir))
  assert.deepEqual(own, ['/etc/passwd'], `nothing else of the machine's: ${shown}`)
  assert.doesNotMatch(options, /current-system|--ro-bind \/nix \/nix/, 'nor its system profile')
})

// The grant, in a planted tree whose sudo notes the profile it loads and whose bwrap starts where the machine lets it:
// `granted` its own path, `anyone` any copy too, `never` its own path but for what the copy is asked, which fails for all.
const GRANT = 'scripts/sandbox-grant'
const granting = (name, lets) => {
  const t = changeTree(name)
  const script = path.join(CHECKOUT, GRANT)
  assert.ok(fs.existsSync(script), `${GRANT} is there`)
  t.write(GRANT, fs.readFileSync(script, 'utf8'), 0o755)
  t.write('bin/sudo', '#!/usr/bin/env bash\necho "$*" >> "$D/sudo"\ncat >> "$D/profile"\n', 0o755)
  const own = path.join(t.work, 'bin/bwrap')
  t.write('bin/bwrap', `#!/usr/bin/env bash
[[ $1 != --version ]] || exit 0
at=$(realpath "$0")
echo "$at" >> "$D/asked"
[[ ${lets} != never || $* != "--unshare-user --ro-bind / / "* ]] || { echo "bwrap: Can't mount" >&2; exit 1; }
[[ -s $D/profile && ( ${lets} == anyone || ( ( ${lets} == granted || ${lets} == never ) && $at == ${own} ) ) ]] || { echo "bwrap: Permission denied" >&2; exit 1; }
`, 0o755)
  const env = envOf(t.dir, { ...GIT_ENV, PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
  const done = spawnSync(GRANT, [], { cwd: t.work, env, encoding: 'utf8', timeout: 60000 })
  return { status: done.status, all: `${done.stdout}${done.stderr}`, own, asked: lines(t.dir, 'asked'), profile: lines(t.dir, 'profile').join('\n'), sudo: lines(t.dir, 'sudo') }
}

test("ac154d: what lets the sandbox start on CI's machines is granted to its program alone, and the step fails when it does not start or another program is let through", () => {
  const granted = granting('sandbox-grant', 'granted')
  assert.equal(granted.status, 0, granted.all)
  assert.equal(granted.sudo.length, 1, 'one command as root, which loads the profile')
  assert.match(granted.sudo[0], /^apparmor_parser /)
  assert.doesNotMatch(granted.sudo[0], /write-cache|-W/, 'into the kernel, and no file')
  assert.deepEqual([...granted.profile.matchAll(/^profile .*$/gm)].map((m) => m[0]), [`profile pinax-sandbox "${granted.own}" flags=(unconfined) {`], 'one profile, of its path and no pattern')
  assert.deepEqual(granted.profile.match(/^ {2}.*$/gm), ['  userns,'], 'and that grant alone')
  assert.ok(granted.asked.includes(granted.own) && granted.asked.some((at) => at !== granted.own), 'both were tried')
  assert.match(granted.all, /another program that asks for the same is refused: bwrap: Permission denied/, 'in the words it was refused with')
  const open = granting('sandbox-grant-open', 'anyone')
  assert.notEqual(open.status, 0, open.all)
  assert.match(open.all, /another program.*was let through/)
  const shut = granting('sandbox-grant-shut', 'nobody')
  assert.notEqual(shut.status, 0, shut.all)
  assert.match(shut.all, /the sandbox cannot start/)
  const never = granting('sandbox-grant-never', 'never')
  assert.notEqual(never.status, 0, 'what fails for the sandbox too shows no refusal')
  assert.doesNotMatch(never.all, /is refused/)
})

test('ac154d: each Linux check job grants and proves the sandbox before its check, whenever it runs it, and no other job does', () => {
  const text = workflowText('ci.yml')
  const jobs = jobsOf(text)
  const condition = (step) => step.match(/^(?:      - |        )if: (.*)$/m)?.[1]
  const steps = stepsOf(text, jobs.linux)
  const grants = steps.filter((s) => s.includes(GRANT))
  assert.equal(grants.length, 1, 'one step, of the job both shares are')
  const check = steps.findIndex((s) => /nix develop -c scripts\/dev check/.test(s))
  assert.ok(steps.indexOf(grants[0]) < check, 'before the check')
  assert.equal(condition(grants[0]), condition(steps[check]), 'run whenever it is')
  assert.match(grants[0], /^        run: nix develop -c scripts\/sandbox-grant$/m)
  assert.doesNotMatch(grants[0], /continue-on-error/)
  assert.match(code(jobs.linux), /share: \[1\/2, 2\/2\]/)
  for (const [name, job] of Object.entries(jobs)) if (name !== 'linux') assert.doesNotMatch(code(job), /sandbox-grant|apparmor/, name)
  assert.doesNotMatch(code(text), /apparmor_restrict|sysctl (?:-w|--write)/, 'the restriction itself is left on')
})
