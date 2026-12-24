// The build loop's offline tests of which CI jobs run the loop's tests, and when: the workflow's own steps, read from
// ci.yml and run by bash in a clone of a planted origin, fetched as the step before them says.
// `scripts/dev test .claude/skills/pinax/test/ci-jobs.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { changeTree, envOf, GIT_ENV } from './harness-check.mjs'
import { CHECKOUT } from './harness.mjs'

const workflow = () => fs.readFileSync(path.join(CHECKOUT, '.github/workflows/ci.yml'), 'utf8')
// A job's lines, from its key under `jobs:` to the next one's.
const jobsOf = (text) => {
  const body = text.slice(text.indexOf('\njobs:\n') + '\njobs:\n'.length)
  return Object.fromEntries(body.split(/^(?=  [\w-]+:$)/m).filter((b) => /^  [\w-]+:\n/.test(b)).map((b) => [b.slice(2, b.indexOf(':')), b]))
}
const code = (text) => text.split('\n').filter((l) => !/^\s*#/.test(l)).join('\n')
// A job's steps, each its lines; an alias (`- *name`) stands for the step anchored `&name`.
const stepsOf = (job) => {
  const all = code(workflow())
  const split = (block) => block.slice(block.indexOf('\n    steps:\n') + '\n    steps:\n'.length).split(/^(?=      - )/m).filter((s) => s.startsWith('      - '))
  const anchored = Object.values(jobsOf(all)).filter((b) => b.includes('\n    steps:\n')).flatMap(split)
  return split(code(job)).map((s) => {
    const alias = s.match(/^      - \*([\w-]+)\s*$/m)
    return alias ? anchored.find((a) => a.startsWith(`      - &${alias[1]}\n`)) : s
  })
}
// A step's script, its `run: |` block.
const scriptOf = (step) => {
  const at = step.indexOf('        run: |\n')
  assert.ok(at >= 0, `the step has a script: ${step}`)
  return step.slice(at + '        run: |\n'.length).split('\n').map((l) => l.slice(10)).join('\n')
}
// The environment a job and its step declare, each expression answered as GitHub would for the event.
const envFor = (job, step, event) => {
  const values = {
    'github.event_name': event.name,
    'github.event.pull_request.base.sha || github.event.before': event.before,
    'github.event.pull_request.base.sha': event.name === 'pull_request' ? event.before : '',
    'matrix.share': '1/2',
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
const merged = (name, moved) => {
  const t = changeTree(name)
  t.sh(['git', 'switch', '-q', '-c', 'story'])
  t.commit({ '.claude/agents/helper.md': 'A helper.\n' }, 'feat(build): a helper')
  t.sh(['git', 'switch', '-q', 'main'])
  if (moved) t.commit({ 'README.md': '# Pinax, again\n' }, 'docs: the readme')
  const before = t.sh(['git', 'rev-parse', 'HEAD'])
  t.sh(['git', 'merge', '-q', '--no-ff', '-m', 'Merge the helper', 'story'])
  t.sh(['git', 'push', '-q', 'origin', 'main'])
  return { ...t, before }
}
// A job's first decision (its step of that id) on the planted merge, pushed to main or (`event`) checked out as GitHub
// checks a pull request out, a merge of its head into its base, in a clone as deep as the job's checkout.
const decides = (t, jobName, id, event = 'push') => {
  const job = jobsOf(workflow())[jobName]
  const step = stepsOf(job).find((s) => new RegExp(`^(?:      - |        )id: ${id}$`, 'm').test(s))
  assert.ok(step, `${jobName} has the step ${id}`)
  const clone = path.join(t.dir, `ci-${jobName}-${event}`)
  t.sh(['git', 'clone', '-q', '--depth', String(depthOf(job, event)), `file://${path.join(t.dir, 'remote.git')}`, clone], t.dir)
  const output = path.join(t.dir, `output-${jobName}-${event}`)
  const env = { ...GIT_ENV, ...envFor(job, step, { name: event, before: t.before }), GITHUB_OUTPUT: output }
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
