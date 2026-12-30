// The build loop's offline tests of which CI jobs run the loop's tests, and when, and of the job `main` requires, which holds
// every share of the Linux check: the workflow's own steps, read from
// ci.yml and run by bash in a clone of a planted origin, fetched as the step before them says.
// `scripts/dev test .claude/skills/pinax/test/ci-jobs.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE } from './harness.mjs'
import { changeTree, envOf, GIT_ENV } from './harness-check.mjs'
import { code, jobsOf, scriptOf, sharesOf, stepsOf as stepsIn, workflowText } from './harness-workflow.mjs'

const workflow = () => workflowText('ci.yml')
// The environment a job and its step declare, each expression answered as GitHub would for the event.
const envFor = (job, step, event, share = '1/2', what = null) => {
  const values = {
    'github.event_name': event.name,
    'github.event.pull_request.base.sha || github.event.before': event.before,
    'github.event.pull_request.base.sha': event.name === 'pull_request' ? event.before : '',
    'matrix.share': share,
    ...(what ? { 'steps.what.outputs.what': what } : {}),
  }
  const declared = [code(job).match(/^    env:\n((?:      [^\n]*\n)+)/m)?.[1], step.match(/^        env:\n((?:          [^\n]*\n)+)/m)?.[1]]
  const env = {}
  for (const line of declared.filter(Boolean).join('').split('\n').filter(Boolean)) {
    const [, key, expression] = line.match(/^\s*(\w+): \$\{\{ (.*) \}\}$/) || []
    assert.ok(key && expression in values, `a variable the test can answer: ${line}`)
    env[key] = values[expression]
  }
  return env
}
const stepsOf = (job) => stepsIn(workflow(), job)
// How deep the job's checkout fetches for the event.
const depthOf = (job, event) => {
  const checkout = stepsOf(job).find((s) => s.includes('actions/checkout@'))
  const said = checkout?.match(/fetch-depth: (?:\$\{\{ github\.event_name == 'push' && (\d+) \|\| \d+ \}\}|(\d+))/)
  if (said?.[2]) return Number(said[2])
  const pushed = Number(said?.[1] || 1)
  return event === 'push' ? pushed : Number(checkout?.match(/\|\| (\d+) \}\}/)?.[1] || 1)
}

// A push to main that merges a branch's change of the loop: `moved` lands another commit on main first, so the merge's
// tree is not the branch head's.
const LOOP_CHANGE = { '.claude/agents/helper.md': 'A helper.\n' }
const merged = (name, moved, files = LOOP_CHANGE) => {
  const t = changeTree(name)
  t.sh(['git', 'switch', '-q', '-c', 'story'])
  t.commit(files, 'feat(build): a helper')
  t.sh(['git', 'switch', '-q', 'main'])
  if (moved) t.commit({ 'README.md': '# Pinax, again\n' }, 'docs: the readme')
  const before = t.sh(['git', 'rev-parse', 'HEAD'])
  t.sh(['git', 'merge', '-q', '--no-ff', '-m', 'Merge the helper', 'story'])
  t.sh(['git', 'push', '-q', 'origin', 'main'])
  return { ...t, before }
}
// A job's first decision (its step of that id) on the planted merge, pushed to main or (`event`) checked out as GitHub
// checks a pull request out, a merge of its head into its base, in a clone as deep as the job's checkout.
const decides = (t, jobName, id, event = 'push', share = '1/2') => {
  const job = jobsOf(workflow())[jobName]
  const step = stepsOf(job).find((s) => new RegExp(`^(?:      - |        )id: ${id}$`, 'm').test(s))
  assert.ok(step, `${jobName} has the step ${id}`)
  const at = `${jobName}-${event}-${share.replace('/', '-')}`
  const clone = path.join(t.dir, `ci-${at}`)
  t.sh(['git', 'clone', '-q', '--depth', String(depthOf(job, event)), `file://${path.join(t.dir, 'remote.git')}`, clone], t.dir)
  const output = path.join(t.dir, `output-${at}`)
  const env = { ...GIT_ENV, ...envFor(job, step, { name: event, before: t.before }, share), GITHUB_OUTPUT: output }
  const done = spawnSync('bash', ['-e', '-c', scriptOf(step)], { cwd: clone, env: envOf(t.dir, env), encoding: 'utf8', timeout: 60000 })
  assert.equal(done.status, 0, `${done.stdout}${done.stderr}`)
  return { said: done.stdout, output: fs.readFileSync(output, 'utf8').split('\n').filter(Boolean) }
}

test("ac111a: CI runs the loop's tests on Linux alone, its Linux jobs every share of them", () => {
  const jobs = jobsOf(workflow())
  assert.doesNotMatch(jobs.loop, /macos/i, "the loop job names no macOS runner, in a step or a line to restore")
  const entries = [...code(jobs.loop).matchAll(/^\s+- \{ platform: (\S+), os: (\S+), shard: (\d+)\/(\d+) \}$/gm)]
  assert.ok(entries.length >= 1, 'the loop job has shares')
  for (const [line, platform, os] of entries) assert.deepEqual([platform, os], ['linux', 'ubuntu-latest'], line)
  const total = Number(entries[0][4])
  assert.equal(total, 2, 'two of them (AC178b)')
  assert.deepEqual(entries.map((e) => `${e[3]}/${e[4]}`).sort(), Array.from({ length: total }, (_, i) => `${i + 1}/${total}`).sort(), 'every share of the loop tests runs')
  assert.doesNotMatch(code(jobs.loop), /^    if:/m, 'no condition turns the loop job off')
  // The whole command, naming no test file: it runs every file of its share.
  const runs = stepsOf(jobs.loop).filter((s) => s.includes('        run: |\n')).map(scriptOf).join('\n')
  const command = runs.split('\n').filter((l) => l.includes('scripts/check.d/loop')).map((l) => l.trim().replace(/^(?:\w+=\S+ )+/, ''))
  assert.deepEqual(command, ['scripts/check.d/loop --shard ${{ matrix.shard }} ${SINCE:+--since "$SINCE"}'])
  // No other job runs them, by any command: the check jobs leave them out.
  for (const [name, job] of Object.entries(jobs).filter(([name]) => name !== 'loop')) {
    assert.doesNotMatch(code(job), /scripts\/check\.d\/loop|skills\/pinax\/test|scripts\/dev test|node --test/, `${name} runs no loop test`)
    // Each line that runs the check, a step's name and what it echoes apart.
    for (const line of code(job).split('\n').filter((l) => l.includes('scripts/dev check') && !/\bname:|\becho /.test(l))) {
      assert.match(line, /--without loop/, `${name}: ${line}`)
    }
  }
})

test("ac111b: a push to main whose tree is its pull request head's runs none of the loop's tests, and one whose tree differs runs them", () => {
  const same = merged('ci-merge-same', false)
  const skipped = decides(same, 'loop', 'touches')
  assert.ok(skipped.output.includes('run=false'), `the loop job ends at its first step: ${skipped.output} ${skipped.said}`)
  const why = /merge[^\n]*pull request head/i
  assert.match(skipped.said, why, 'and says why')
  // A pull request's run is no merge to leave out, though its checkout is a merge of that same tree.
  const pull = decides(same, 'loop', 'touches', 'pull_request')
  assert.ok(pull.output.includes('run=true'), `a pull request runs them: ${pull.output} ${pull.said}`)
  assert.doesNotMatch(pull.said, why)
  const differs = merged('ci-merge-differs', true)
  const ran = decides(differs, 'loop', 'touches')
  assert.ok(ran.output.includes('run=true'), `a merge whose tree differs runs them: ${ran.output} ${ran.said}`)
  assert.doesNotMatch(ran.said, why, 'and gives no false reason')
  // Every step after the first is skipped with it.
  const steps = stepsOf(jobsOf(workflow()).loop)
  const first = steps.findIndex((s) => /id: touches$/m.test(s))
  assert.ok(first === 1 && steps[0].includes('actions/checkout@'), 'only the checkout comes before the decision')
  const after = steps.slice(first + 1)
  assert.ok(after.length >= 3)
  // Exactly these conditions: a longer one could turn a step off where the tests are to run.
  const allowed = ["steps.touches.outputs.run == 'true'", "always() && steps.junit.outputs.name != ''"]
  for (const s of after) assert.ok(allowed.includes(s.match(/^(?:      - |        )if: (.*)$/m)?.[1]), s)
  // The check jobs tell the same two merges apart as the loop job does.
  assert.ok(decides(same, 'linux', 'what').output.includes('what=merge'))
  assert.ok(decides(differs, 'linux', 'what').output.includes('what=all'))
})

// The job of the name the ruleset on main requires, which passes only when every share of the matrix under `under` did.
const holdsEveryShare = (required, under) => {
  const jobs = jobsOf(workflow())
  const named = Object.entries(jobs).filter(([, job]) => code(job).includes(`\n    name: ${required}\n`))
  assert.equal(named.length, 1, `one job of the name ${required}`)
  const [[name, gate]] = named
  // Every job of the matrix is under the one job it needs, so none can be left out of its result.
  assert.match(code(gate), new RegExp(`^    needs: ${under}$`, 'm'), name)
  assert.match(code(gate), /^    if: always\(\)$/m, 'it runs, and so fails, whatever became of the shares')
  const steps = stepsOf(gate)
  assert.equal(steps.length, 1)
  assert.doesNotMatch(steps[0], /^(?:      - |        )if: /m, 'its one step always runs')
  const [, variable] = steps[0].match(new RegExp(`^          (\\w+): \\$\\{\\{ needs\\.${under}\\.result \\}\\}$`, 'm')) || []
  assert.ok(variable, `it reads their result: ${steps[0]}`)
  const passes = (result) => spawnSync('bash', ['-e', '-c', scriptOf(steps[0])], { env: { ...process.env, [variable]: result } }).status === 0
  assert.ok(passes('success'))
  for (const result of ['failure', 'cancelled', 'skipped', '']) assert.ok(!passes(result), `with one share: '${result}'`)
  for (const [what, job] of [['the shares', jobs[under]], ['the job', gate]]) assert.doesNotMatch(code(job), /continue-on-error/, `${what} hide no failure`)
  assert.doesNotMatch(code(jobs[under]), /^    if:/m, 'no condition leaves the shares out')
}

test('ac160a: the job main requires passes only when every share of the Linux check did', () => holdsEveryShare('check (linux, nix)', 'linux'))

test("ac178b: the name main requires of the loop's tests passes only when both of their jobs did", () => holdsEveryShare('loop tests (linux, 1/1)', 'loop'))

test("ac178a: a pull request that touches of the loop's paths its epic alone runs none of the loop's tests in CI, says why, and still runs prose", () => {
  const EPIC = { 'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nA story.\n' }
  const text = merged('ci-epic-alone', false, EPIC)
  const left = decides(text, 'loop', 'touches', 'pull_request')
  assert.ok(left.output.includes('run=false'), `${left.output} ${left.said}`)
  assert.match(left.said, /ep16-build-loop\.md/, 'names what it touches')
  assert.match(left.said, /none of the loop's tests reads/, 'and why that runs none')
  assert.doesNotMatch(left.said, /touches none of the loop's paths/, 'and gives no false reason')
  assert.ok(decides(text, 'linux', 'what', 'pull_request', '1/6').output.includes('what=loop'), "prose runs, by the class of the loop's own files")
  const beside = merged('ci-epic-beside', false, { ...EPIC, 'AGENTS.md': '# Rules, again\n' })
  const ran = decides(beside, 'loop', 'touches', 'pull_request')
  assert.ok(ran.output.includes('run=true'), `the epic beside the rules: ${ran.output} ${ran.said}`)
})

test('ac160a: a share of the Linux check leaves its tests out only for a reason it states', () => {
  const linux = jobsOf(workflow()).linux
  const shares = sharesOf(linux)
  const [same, differs] = [merged('ci-share-same', false), merged('ci-share-differs', true)]
  const check = stepsOf(linux).filter((s) => /scripts\/dev check --without loop/.test(s))
  assert.equal(check.length, 1)
  assert.match(check[0], /^        if: steps\.what\.outputs\.run == 'true' && \(steps\.what\.outputs\.what != 'merge' \|\| steps\.cache\.outputs\.cache-hit != 'true'\)$/m)
  for (const share of shares) {
    assert.ok(decides(differs, 'linux', 'what', 'push', share).output.includes('run=true'), `${share} runs its tests`)
    const left = decides(same, 'linux', 'what', 'push', share)
    assert.ok(left.output.includes('what=merge'), share)
    assert.equal(left.output.includes('run=true'), share.startsWith('1/'), `${share}: the first alone keeps the compile cache`)
    assert.match(left.said, /no tests run/, `${share} says why`)
  }
  // A pull request of documents alone, or of the loop's own files alone, as GitHub checks it out.
  for (const [what, files, runs] of [
    ['documents', { 'docs/design/epics/ep03-a.md': '# EP03: A, again\n' }, (share) => share.startsWith('1/')],
    ['loop', LOOP_CHANGE, () => false],
  ]) {
    const pull = merged(`ci-share-${what}`, false, files)
    for (const share of shares) {
      const left = decides(pull, 'linux', 'what', 'pull_request', share)
      assert.ok(left.output.includes(`what=${what}`), `${share}: ${left.said}`)
      assert.equal(left.output.includes('run=true'), runs(share), `${what}, ${share}`)
      assert.match(left.said, what === 'loop' ? /^The loop's own files alone\b.*left out/m : /^Documents alone: .*(?:left out|skipped)/m, `${share} says why`)
      for (const [, named] of left.said.matchAll(/check \(linux, ([^)]*)\)/g)) assert.ok(shares.includes(named), `${share} names a share there is: ${named}`)
    }
  }
  // What the first share alone does is the first's whatever their number.
  const first = stepsOf(linux).flatMap((s) => s.match(/matrix\.share [=!]= '[^']*'|startsWith\(matrix\.share, '[^']*'\)/g) || [])
  assert.equal(first.length, 2, `prose of the loop's own files, and the compile cache's save: ${first}`)
  for (const said of first) assert.ok([`matrix.share == '1/${shares.length}'`, "startsWith(matrix.share, '1/')"].includes(said), said)
})

// What a job of the Linux check asks of scripts/dev, given what its first step decided, a stand-in for nix saying it.
const CHECK = 'develop -c scripts/dev check --without loop --junit tmp/check/junit'
const asking = (name) => {
  const linux = jobsOf(workflow()).linux
  const step = stepsOf(linux).find((s) => /scripts\/dev check --without loop/.test(s))
  const dir = path.join(changeTree(name).dir, 'bin')
  fs.mkdirSync(dir)
  fs.writeFileSync(path.join(dir, 'nix'), '#!/usr/bin/env bash\necho "$*"\n', { mode: 0o755 })
  return (share, what, event) => {
    const env = { ...envFor(linux, step, event, share, what), PATH: `${dir}:${process.env.PATH}` }
    const done = spawnSync('bash', ['-e', '-c', scriptOf(step)], { env: envOf(dir, env), encoding: 'utf8' })
    assert.equal(done.status, 0, done.stderr)
    return done.stdout.trim()
  }
}

test("AC258c: a pull request of documents and the loop's own files together runs the documents' checks in the first share and ends the others at once, and the loop's jobs decide for themselves", () => {
  const both = merged('ci-share-both', false, { ...LOOP_CHANGE, 'docs/design/epics/ep03-a.md': '# EP03: A, again\n' })
  const asked = asking('ci-share-both-runs')
  // The first share checks the pull request's range, and skips no step it needs but those of a merge.
  const checksIt = (left, share) => {
    assert.ok(left.output.includes('run=true'), `${share}: ${left.output} ${left.said}`)
    const what = left.output.find((l) => l.startsWith('what=')).slice('what='.length)
    assert.ok(!['merge', 'loop', 'all'].includes(what), `${share}: ${what}`)
    assert.equal(asked(share, what, { name: 'pull_request', before: 'abc' }), `${CHECK} --tests-share ${share} --since abc`)
  }
  for (const share of sharesOf(jobsOf(workflow()).linux)) {
    const left = decides(both, 'linux', 'what', 'pull_request', share)
    if (share.startsWith('1/')) checksIt(left, share)
    else assert.ok(left.output.includes('run=false'), `${share}: ${left.output} ${left.said}`)
    assert.match(left.said, /^Documents and the loop's own files alone: .*(?:left out|skipped)/m, `${share} says why`)
  }
  assert.ok(decides(both, 'loop', 'touches', 'pull_request').output.includes('run=true'), "a loop path its tests read runs them")
  const epics = merged('ci-epics-both', false, { 'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nA story.\n', 'docs/design/epics/ep03-a.md': '# EP03: A, again\n' })
  checksIt(decides(epics, 'linux', 'what', 'pull_request', '1/6'), '1/6')
  assert.ok(decides(epics, 'loop', 'touches', 'pull_request').output.includes('run=false'), "the loop's epic alone of its paths runs none")
  const beside = merged('ci-both-beside', false, { ...LOOP_CHANGE, 'README.md': '# Pinax, again\n', 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' })
  assert.ok(decides(beside, 'linux', 'what', 'pull_request', '2/6').output.includes('what=all'))
})

test("ac160a: each job of the Linux check runs its own share's tests, and none of them only on a merge", () => {
  const linux = jobsOf(workflow()).linux
  const asked = asking('ci-share-runs')
  const [pull, push] = [{ name: 'pull_request', before: 'abc' }, { name: 'push', before: 'abc' }]
  for (const share of sharesOf(linux)) {
    assert.equal(asked(share, 'all', pull), `${CHECK} --tests-share ${share} --since abc`)
    assert.equal(asked(share, 'documents', pull), `${CHECK} --tests-share ${share} --since abc`)
    // The first of a push may also build what the others do, for the cache it saves (dev-shares.test.mjs).
    const said = asked(share, 'all', push)
    if (share.startsWith('1/')) assert.ok(`${said} `.startsWith(`${CHECK} --tests-share ${share} `), said)
    else assert.equal(said, `${CHECK} --tests-share ${share}`)
    assert.equal(asked(share, 'merge', push), `${CHECK} --no-run`)
  }
})

test('ac176c: CI runs six Linux shares, all under the job main requires', () => {
  const jobs = jobsOf(workflow())
  assert.deepEqual(sharesOf(jobs.linux), ['1/6', '2/6', '3/6', '4/6', '5/6', '6/6'])
  assert.match(code(jobs.linux), /^    name: check \(linux, \$\{\{ matrix\.share \}\}\)$/m)
  const [gate] = Object.values(jobs).filter((job) => /^    name: check \(linux, nix\)$/m.test(code(job)))
  assert.match(code(gate), /^    needs: linux$/m, 'what it asks of their result, the test above runs')
})

test('ac176d: the Linux check restores its compile cache while Nix installs and the dev shell is fetched, under a key that holds flake.lock', () => {
  const steps = stepsOf(jobsOf(workflow()).linux)
  const at = (re) => {
    const found = steps.flatMap((s, i) => (re.test(s) ? [i] : []))
    assert.equal(found.length, 1, `one step of ${re}`)
    return found[0]
  }
  const [cache, nix, shell, waited] = [at(/uses: Swatinem\/rust-cache@/), at(/uses: cachix\/install-nix-action@/), at(/nix develop -c which cargo/), at(/^(?:      - |        )wait: cache$/m)]
  assert.ok(cache < nix && nix < shell && shell < waited, `${[cache, nix, shell, waited]}`)
  assert.match(steps[cache], /^        id: cache$/m)
  assert.match(steps[cache], /^        background: true$/m)
  assert.match(steps[cache], /^          key: .*hashFiles\('flake\.lock'\)/m)
  // Skipped with the steps beside it, and the wait, which GitHub passes when what it waits for was skipped, never is.
  const condition = (i) => steps[i].match(/^(?:      - |        )if: (.*)$/m)?.[1]
  assert.equal(condition(cache), condition(nix))
  assert.equal(condition(waited), undefined)
  // Nothing reads what it restored before the wait.
  for (const step of steps.slice(0, waited)) assert.doesNotMatch(step, /steps\.cache\.|\btarget\b|scripts\/dev /)
})

test('ac176f: a check job may take 40 minutes, for one with no compile cache, which compiles every library optimised', () => {
  const jobs = jobsOf(workflow())
  for (const name of ['linux', 'macos']) assert.match(code(jobs[name]), /^    timeout-minutes: 40$/m, name)
})

test("ac218d: each compile cache's key holds the profiles of the root's manifest, which rust-cache does not read, and nothing else of it", () => {
  const caching = ['ci.yml', 'site.yml'].flatMap((file) => Object.values(jobsOf(workflowText(file))).map((job) => stepsIn(workflowText(file), job))).filter((steps) => steps.some((s) => /uses: Swatinem\/rust-cache@/.test(s)))
  assert.equal(caching.length, 3, "Linux's check, macOS's and the site's")
  const dir = fs.mkdtempSync(path.join(BASE, 'profiles-'))
  const digest = (step, manifest) => {
    fs.writeFileSync(path.join(dir, 'Cargo.toml'), manifest)
    fs.writeFileSync(path.join(dir, 'output'), '')
    const done = spawnSync('bash', ['-eo', 'pipefail', '-c', step.match(/^        run: (.*)$/m)[1]], { cwd: dir, env: { PATH: process.env.PATH, GITHUB_OUTPUT: path.join(dir, 'output') }, encoding: 'utf8' })
    assert.equal(done.status, 0, done.stderr)
    return fs.readFileSync(path.join(dir, 'output'), 'utf8').match(/^digest=([0-9a-f]{16})$/m)[1]
  }
  const manifest = (version, level) => `[workspace.package]\nversion = "${version}"\n\n# Why.\n[profile.dev.package."*"]\nopt-level = ${level}\n\n[profile.release]\ndebug = false\n`
  const said = caching.map((steps) => {
    const at = steps.findIndex((s) => /^        id: profiles$/m.test(s))
    const cache = steps.findIndex((s) => /uses: Swatinem\/rust-cache@/.test(s))
    assert.ok(at >= 0 && at < cache, 'the digest is there before the cache asks for it')
    assert.match(steps[cache], /^          key: .*\$\{\{ steps\.profiles\.outputs\.digest \}\}$/m)
    const [was, released, changed] = [manifest('1.0.0', 2), manifest('1.1.0', 2), manifest('1.0.0', 1)].map((m) => digest(steps[at], m))
    assert.equal(released, was, 'a release keeps the cache')
    assert.notEqual(changed, was, 'another profile does not')
    return was
  })
  assert.equal(new Set(said).size, 1, "the site reads the cache of Linux's check, so they say it alike")
})
