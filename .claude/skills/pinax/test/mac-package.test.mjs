// The build loop's offline tests of the macOS package's workflow: the one question its Linux job asks, run against a
// stubbed nix and a stubbed cache, and the jobs that ask it and act on it, read from the workflow.
// `scripts/dev test .claude/skills/pinax/test/mac-package.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawn, spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
import { test } from 'node:test'
import { changeTree, envOf, GIT_ENV } from './harness-check.mjs'
import { BASE, CHECKOUT } from './harness.mjs'
import { code, jobsOf, stepsOf, workflowText } from './harness-workflow.mjs'

const WORKFLOW = '.github/workflows/mac-package.yml'
const QUESTION = 'scripts/mac-wanted.mjs'
const HASH = 'qilfqvbxzp5n5yc1h317q10w4xlywqf8'
const STORE_PATH = `/nix/store/${HASH}-pinax-0.1.0`

// The question asked of the cache at `url`, with a nix that prints `nixSays` or fails.
const ask = async (name, url, nixSays = `printf '%s' ${STORE_PATH}`, ...rest) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'bin'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'bin/nix'), `#!/usr/bin/env bash\necho "$*" >> "${dir}/asked"\n${nixSays}\n`, { mode: 0o755 })
  const output = path.join(dir, 'output')
  fs.writeFileSync(output, '')
  const env = { ...process.env, PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, GITHUB_OUTPUT: output }
  const child = spawn('node', [path.join(CHECKOUT, QUESTION), url, ...rest], { cwd: CHECKOUT, env })
  let said = ''
  child.stdout.on('data', (d) => (said += d))
  child.stderr.on('data', (d) => (said += d))
  const status = await new Promise((done) => child.on('close', done))
  const asked = fs.existsSync(path.join(dir, 'asked')) ? fs.readFileSync(path.join(dir, 'asked'), 'utf8') : ''
  return { status, said, asked, output: fs.readFileSync(output, 'utf8') }
}

// A stubbed cache that answers every request with `answer`, a status, hangs up, or never answers.
const cache = async (answer, use) => {
  const requests = []
  const server = http.createServer((req, res) => {
    requests.push(req.url)
    if (answer === 'hang up') return req.socket.destroy()
    if (answer !== 'silence') res.writeHead(answer).end()
  })
  await new Promise((done) => server.listen(0, '127.0.0.1', done))
  try {
    return await use(`http://127.0.0.1:${server.address().port}`, requests)
  } finally {
    server.closeAllConnections()
    await new Promise((done) => server.close(done))
  }
}

const source = () => workflowText('mac-package.yml')
const workflow = () => code(source())
// The job that asks, on Linux, and the Mac's job.
const bothJobs = () => {
  const jobs = Object.entries(jobsOf(workflow()))
  const asking = jobs.find(([, job]) => /runs-on: ubuntu-/.test(job))
  const mac = jobs.find(([, job]) => /runs-on: macos-/.test(job))
  assert.ok(asking && mac && jobs.length === 2, `one job on Linux and one on a Mac: ${jobs.map(([name]) => name)}`)
  return { asking: { name: asking[0], text: asking[1] }, mac: { name: mac[0], text: mac[1] } }
}

test('ac151a: the question ends with no Mac when the cache holds the path, saying the path and that it is there', async () => {
  await cache(200, async (url, requests) => {
    const done = await ask('ac151a-held', url)
    assert.equal(done.status, 0, done.said)
    assert.match(done.asked, /^eval .*\.#packages\.aarch64-darwin\.default\.undated\.outPath$/m, 'Nix is asked for the Mac package of this tree')
    assert.deepEqual(requests, [`/${HASH}.narinfo`], 'the cache is asked for that path')
    assert.equal(done.output, 'wanted=false\n')
    assert.ok(done.said.includes(STORE_PATH), done.said)
    assert.match(done.said, /the cache holds .*: no Mac is asked for/, done.said)
  })
})

test('ac151a: the question asks for a Mac when the cache lacks the path or gives no clear answer', async () => {
  // A cache that takes the connection and never answers is waited for only as long as the question is told, in seconds.
  for (const answer of [204, 403, 404, 429, 500, 503, 'hang up', 'silence']) {
    await cache(answer, async (url) => {
      const done = await ask(`ac151a-${String(answer).replace(' ', '-')}`, url, undefined, ...(answer === 'silence' ? ['0.2'] : []))
      assert.equal(done.status, 0, `${answer}: ${done.said}`)
      assert.equal(done.output, 'wanted=true\n', `${answer}: ${done.said}`)
      assert.ok(done.said.includes(STORE_PATH), `${answer}: ${done.said}`)
      assert.match(done.said, /a Mac is asked for/, `${answer}: ${done.said}`)
      assert.doesNotMatch(done.said, /holds|no Mac/, `${answer}: ${done.said}`)
    })
  }
  // Nothing listening at all.
  const gone = await cache(200, async (url) => url)
  const done = await ask('ac151a-none', gone)
  assert.equal(done.status, 0, done.said)
  assert.equal(done.output, 'wanted=true\n', done.said)
})

test('ac151a: a Nix that gives no path fails the question with its words', async () => {
  await cache(200, async (url, requests) => {
    for (const [name, nix] of [['failing', 'echo "error: attribute missing" >&2; exit 1'], ['silent', 'true']]) {
      const done = await ask(`ac151a-nix-${name}`, url, nix)
      assert.notEqual(done.status, 0, `${name}: ${done.said}`)
      assert.equal(done.output, '', `${name}: no verdict`)
      if (name === 'failing') assert.match(done.said, /attribute missing/)
    }
    assert.deepEqual(requests, [], 'the cache is not asked')
  })
})

const INSTALL = /uses: cachix\/install-nix-action@[0-9a-f]{40}/

test("ac151a: the Linux job installs Nix, asks the question of the workflow's cache and hands its answer to the Mac's job", () => {
  const { asking, mac } = bothJobs()
  const steps = stepsOf(source(), asking.text)
  const asks = steps.findIndex((s) => /run: node scripts\/mac-wanted\.mjs "?https:\/\/(\$\{\{ env\.CACHIX \}\}|\$CACHIX)\.cachix\.org"?$/m.test(s))
  assert.ok(asks >= 0, asking.text)
  const installs = steps.findIndex((s) => INSTALL.test(s))
  assert.ok(installs >= 0 && installs < asks, `Nix is installed before it is asked: ${asking.text}`)
  const id = steps[asks].match(/^(?:      - |        )id: (\S+)$/m)?.[1]
  assert.ok(id, 'the asking step has an id')
  assert.match(asking.text, new RegExp(`^    outputs:\\n      wanted: \\$\\{\\{ steps\\.${id}\\.outputs\\.wanted \\}\\}$`, 'm'))
  assert.match(mac.text, new RegExp(`^    needs: ${asking.name}$`, 'm'))
  assert.match(mac.text, new RegExp(`^    if: needs\\.${asking.name}\\.outputs\\.wanted == 'true'$`, 'm'))
})

test("ac151c: it runs after each merge and once an hour for main's tip, and the Mac's job alone waits in a group that cancels none in progress", () => {
  const text = workflow()
  const on = text.slice(text.indexOf('\non:\n') + 1, text.indexOf('\npermissions:')).trim()
  // The whole of the triggers: no path filter, which would be a list of files kept, and nothing beside these two.
  assert.match(on, /^on:\n  push:\n    branches: \[main\]\n  schedule:\n    - cron: ['"]\d{1,2} \* \* \* \*['"]$/)
  const { asking, mac } = bothJobs()
  assert.doesNotMatch(text, /^concurrency:/m, 'no group holds the whole run')
  assert.doesNotMatch(asking.text, /concurrency:/)
  assert.match(mac.text, /^    concurrency:\n      group: mac-package\n      cancel-in-progress: false$/m)
  // main's tip as it is when the job starts, never the commit the run began at, and the package built there is the one
  // asked about.
  for (const job of [asking, mac]) assert.match(job.text, /uses: actions\/checkout@\S+.*\n        with:\n          ref: main$/m, job.name)
  const steps = stepsOf(source(), mac.text)
  const builds = steps.findIndex((s) => /run: nix build \.#default --no-link --print-build-logs$/m.test(s))
  assert.ok(builds > steps.findIndex((s) => INSTALL.test(s)) && builds > steps.findIndex((s) => /cachix-action@/.test(s)), `the Mac's job builds the package once it can push it: ${mac.text}`)
  // A package built meanwhile is downloaded: the Mac's job reads the cache it writes, trusting its key.
  assert.match(mac.text, /extra-substituters = https:\/\/\$\{\{ env\.CACHIX \}\}\.cachix\.org$/m)
  assert.match(mac.text, /extra-trusted-public-keys = \$\{\{ env\.CACHIX_KEY \}\}$/m)
})

test("ac151e: the Linux job holds no secret and writes nothing to the cache; the Mac's job alone has the cache's environment", () => {
  const { asking, mac } = bothJobs()
  // Everything but the Mac's job, what every job inherits included.
  const others = workflow().replace(mac.text, '')
  assert.doesNotMatch(others, /secrets|environment:|cachix-action|authToken|cachix push/, others)
  assert.match(mac.text, /^    environment: cachix$/m)
  assert.match(mac.text, /authToken: \$\{\{ secrets\.CACHIX_AUTH_TOKEN \}\}/)
  assert.match(workflow(), /^permissions:\n  contents: read$/m)
  for (const job of [asking, mac]) assert.doesNotMatch(job.text, /permissions:/, `${job.name} widens nothing`)
})

test("ac151g: the loop's tests run when the workflow changes, or what decides whether a Mac is asked for", () => {
  const touched = (name, rel) => {
    const t = changeTree(name)
    fs.mkdirSync(path.dirname(path.join(t.work, rel)), { recursive: true })
    fs.writeFileSync(path.join(t.work, rel), 'changed\n')
    const done = spawnSync('node', ['.claude/skills/pinax/loop/touches.mjs'], { cwd: t.work, env: envOf(t.dir, GIT_ENV), encoding: 'utf8' })
    return done.stdout.split('\n')[0]
  }
  assert.match(touched('ac151g-workflow', WORKFLOW), /^run: /)
  assert.match(touched('ac151g-question', QUESTION), /^run: /)
})

test("ac151c: the loop asks GitHub for CI's runs alone, so none of the Mac package's", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/loop/config.json'), 'utf8'))
  assert.equal(cfg.ci.workflow, 'ci.yml')
  assert.notEqual(source().match(/^name: (.*)$/m)[1], workflowText(cfg.ci.workflow).match(/^name: (.*)$/m)[1])
})
