// The build loop's offline tests of judge: `scripts/dev test .claude/skills/pinax/test/judge.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, world, reportOf, LOOP_FILE, proposer, assessed, proposalsOf, landChange, series, tallied, changeOf, lineOf } from './harness.mjs'

const noLine = (text, ...words) => assert.ok(!text.split('\n').some((l) => words.every((x) => l.includes(x))), `no line holds ${words.join(', ')}: ${text}`)

test('a landed loop change is judged once five builds of a size ran on it, against the builds before it and its expectations', () => {
  const w = world('judge-cost')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 6, start, { dollars: 12, minutes: 60 })
  const one = assessed('Give the builder a fact sheet', ['.claude/skills/pinax/skills/retro/SKILL.md'])
  const two = { ...assessed('Trim the brief', ['.claude/skills/pinax/skills/retro/SKILL.md']), expectations: [{ size: 'M', measure: 'dollars', change: -0.5 }] }
  assert.equal(w.loop('retro', 'record', proposer(w, 'p7', [one, two])).status, 0)
  const ids = proposalsOf(w).map((p) => p.id)
  for (const id of ids) assert.equal(w.loop('retro', 'decide', id, '--accept', 'ST07').status, 0)
  const { head } = landChange(w, 'ST07')
  series(w, 14, 4, head, { dollars: 16, minutes: 80 })

  let { out, text } = tallied(w)
  let change = changeOf(out, 'ST07')
  assert.equal(change.commit, head, 'the change is the commit that landed it')
  assert.deepEqual([...change.proposals].sort(), [...ids].sort())
  let m = change.sizes.M
  assert.equal(m.after.builds, 4)
  assert.equal(m.verdict, 'too early')
  assert.deepEqual(m.regressions, [])
  assert.ok(m.expectations.every((e) => e.measured === null), JSON.stringify(m.expectations))
  noLine(text, 'ST07', 'regression')

  series(w, 14, 1, head, { dollars: 16, minutes: 80 }, 4)
  ;({ out, text } = tallied(w))
  m = changeOf(out, 'ST07').sizes.M
  assert.equal(m.after.builds, 5)
  assert.equal(m.before.builds, 6)
  assert.deepEqual([m.before.dollars, m.after.dollars], [12, 16])
  assert.deepEqual([m.before.minutes, m.after.minutes], [60, 80])
  assert.deepEqual([...m.regressions].sort(), ['dollars', 'minutes'])
  assert.equal(m.verdict, 'regressed')
  const expected = Object.fromEntries(m.expectations.map((e) => [e.measure, [e.expected, e.measured]]))
  assert.deepEqual(expected, { dollars: [-2, 4], minutes: [-4, 20] })
  const regression = lineOf(text, 'ST07', 'regression')
  for (const x of ['$12.00', '$16.00', '60 min', '80 min', 'David']) assert.ok(regression.includes(x), `${x} in ${regression}`)
  assert.ok(text.includes('-$2.00') && text.includes('+$4.00'), text)
  assert.equal(w.sh(['git', 'rev-parse', 'origin/main']), head, 'the tally reverted nothing')
})

test('a loop change no proposal made gets the regression check alone, and a change outside the loop is not judged', () => {
  const w = world('judge-alone')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'ST08')
  series(w, 14, 5, head, { dollars: 16, minutes: 61 })
  const outside = landChange(w, 'ST09', 'crates/pinax-kernel/src/more.rs')
  series(w, 15, 5, outside.head)
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST08').sizes.M
  assert.deepEqual(changeOf(out, 'ST08').proposals, [])
  assert.deepEqual(m.regressions, ['dollars'])
  assert.deepEqual(m.expectations, [])
  const regression = lineOf(text, 'ST08', 'regression')
  assert.ok(regression.includes('$12.00') && regression.includes('$16.00'), regression)
  assert.ok(!out.changes.some((c) => c.stories.includes('ST09')), 'a change outside the loop is not judged')
})

test("a product story that regenerates the loop's table of the declaration is no loop change", () => {
  const w = world('judge-generated')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const table = JSON.parse(fs.readFileSync(path.join(w.work, LOOP_FILE('declaration.json')), 'utf8'))
  const regenerated = `${JSON.stringify({ ...table, about: `${table.about} Regenerated.` }, null, 2)}\n`
  const { head } = landChange(w, 'ST10', 'docs/design/architecture/architecture.toml', { also: { [LOOP_FILE('declaration.json')]: regenerated } })
  assert.ok(w.sh(['git', 'show', '--name-only', '--format=', head]).includes(LOOP_FILE('declaration.json')), 'the story regenerated the table')
  series(w, 14, 5, head, { dollars: 16 })
  const { out } = tallied(w)
  assert.ok(!out.changes.some((c) => c.stories.includes('ST10')), `a generated file of the loop makes no loop change: ${JSON.stringify(out.changes)}`)
})

test('the build that lands a loop change ran on the loop its brief ran, before the change', () => {
  const w = world('judge-ran-on')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'ST07')
  // Its report ran after the push, on the loop the change brought; its brief ran before, on the loop as it was.
  const own = reportOf('ST07', { size: 'M', dollars: 40, at: '2026-12-13T20:00:00Z', start: '2026-12-13T19:00:00Z', end: '2026-12-13T20:00:00Z' })
  own.usage.minutes = 200
  own.loop = { source: 'origin/main', commit: head, digest: 'x' }
  w.report('ST07', own)
  fs.writeFileSync(
    path.join(w.work, 'tmp', 'loop', 'ST07', 'events.jsonl'),
    `${JSON.stringify({ step: 'brief', at: '2026-12-13T19:00:00Z', exit: 0, loop: { source: 'origin/main', commit: start } })}\n`,
  )
  series(w, 14, 5, head)
  const m = changeOf(tallied(w).out, 'ST07').sizes.M
  assert.ok(!m.after.stories.includes('ST07') && m.before.stories.includes('ST07'), JSON.stringify(m))
})

test('critical and high findings that rise are a regression though cost and time fell', () => {
  const w = world('judge-severe')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 6, start, { severities: { low: 1 } })
  const { head } = landChange(w, 'ST07')
  series(w, 14, 3, head, { dollars: 8, minutes: 40, severities: { high: 1, low: 1 } })
  series(w, 14, 2, head, { dollars: 8, minutes: 40, severities: { critical: 1, low: 1 } }, 3)
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.ok(m.quality, `the judge weighs quality: ${JSON.stringify(m)}`)
  assert.ok(m.after.dollars < m.before.dollars)
  assert.deepEqual([m.quality.severe.before, m.quality.severe.after], [0, 1])
  const after = m.quality.findings.by_severity.after
  assert.deepEqual([after.high, after.critical], [0.6, 0.4])
  assert.ok(m.regressions.includes('severe') && !m.regressions.includes('dollars'), JSON.stringify(m.regressions))
  assert.equal(m.verdict, 'regressed')
  const line = lineOf(text, '(ST07)', 'regression')
  assert.ok(line.includes('critical and high') && line.includes('0 a build before') && line.includes('1 after'), line)
})

test('findings that rise within their threshold are no regression', () => {
  const w = world('judge-findings')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'ST07')
  series(w, 14, 5, head, { severities: { low: 1 } })
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.equal(m.quality.findings.after, 1)
  assert.deepEqual(m.regressions, [])
  assert.equal(m.verdict, 'held')
  noLine(text, 'ST07', 'regression')
})

test('CI runs red on the pushed head are a quality signal, and a report that never counted them weighs on neither side', () => {
  let w = world('judge-ci')
  let start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  let { head } = landChange(w, 'ST07')
  series(w, 14, 5, head, { ciRed: 1 })
  let { out, text } = tallied(w)
  let m = changeOf(out, 'ST07').sizes.M
  assert.deepEqual([m.quality.ci_red.before, m.quality.ci_red.after], [0, 1])
  assert.deepEqual(m.regressions, ['ci_red'])
  lineOf(text, '(ST07)', 'regression', 'CI runs red')

  w = world('judge-ci-unknown')
  start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start, { ciRed: null })
  ;({ head } = landChange(w, 'ST07'))
  series(w, 14, 5, head, { ciRed: 1 })
  ;({ out, text } = tallied(w))
  m = changeOf(out, 'ST07').sizes.M
  assert.deepEqual([m.quality.ci_red.before, m.quality.ci_red.after], [null, 1])
  assert.deepEqual(m.regressions, [])
  assert.equal(m.verdict, 'held')
})

test("a fix of landed code is linked by its Fixes-story: trailer to the story that landed it, and counted once against its build", () => {
  const w = world('judge-defects')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'ST07')
  const after = series(w, 14, 5, head)
  const fixes = [landChange(w, 'ST20', 'crates/pinax-kernel/src/fix.rs', { fixes: after[0] }).first, landChange(w, 'ST21', 'crates/pinax-kernel/src/fix2.rs', { fixes: after[1], commits: 2 }).first]
  const { out, text } = tallied(w)
  assert.deepEqual(
    (out.defects || []).map((d) => [d.commit, d.story, d.fixes]).sort(),
    [
      [fixes[0], 'ST20', after[0]],
      [fixes[1], 'ST21', after[1]],
    ].sort(),
    'one defect for each story a fix names, at its first commit, however many commits the fix took',
  )
  const m = changeOf(out, 'ST07').sizes.M
  assert.deepEqual([m.quality.defects.before, m.quality.defects.after], [0, 0.4])
  assert.ok(m.regressions.includes('defects'), JSON.stringify(m.regressions))
  lineOf(text, '(ST07)', 'regression', 'defects')
  assert.ok(!out.changes.some((c) => c.stories.includes('ST20') || c.stories.includes('ST21')), 'a fix outside the loop is no loop change')
})

test('loop changes whose windows of builds overlap are named as one set, and nothing reverts itself', () => {
  const w = world('judge-sets')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 12, 5, start)
  const seven = landChange(w, 'ST07').head
  series(w, 13, 2, seven)
  const eight = landChange(w, 'ST08', '.claude/skills/pinax/skills/review/SKILL.md').head
  series(w, 14, 5, eight, { dollars: 16 })
  const nine = landChange(w, 'ST09', '.claude/skills/pinax/skills/feat/SKILL.md').head
  series(w, 15, 5, nine, { dollars: 16 })
  const { out, text } = tallied(w)
  assert.deepEqual(changeOf(out, 'ST07').shared, [eight])
  assert.deepEqual(changeOf(out, 'ST08').shared, [seven])
  assert.deepEqual(changeOf(out, 'ST09').shared, [])
  for (const story of ['ST07', 'ST08']) {
    const line = lineOf(text, `(${story})`, 'regression')
    assert.ok(line.includes('set') && line.includes('ST07') && line.includes('ST08'), line)
  }
  assert.ok(lineOf(text, '(ST08)', 'shares').includes('ST07'))
  noLine(text, '(ST09)', 'shares')
  assert.equal(w.sh(['git', 'rev-parse', 'origin/main']), nine, 'the tally reverted nothing')
})

test('AGENTS.md and the feat skill say how a fix of landed code names its story, and the README that loop changes are judged', () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const commits = read('AGENTS.md').split('\n## ').find((s) => s.startsWith('Commits'))
  assert.ok(commits && commits.includes('Fixes-story: <'), "AGENTS.md's Commits names the Fixes-story: trailer")
  assert.ok(read('.claude/skills/pinax/skills/feat/SKILL.md').includes('Fixes-story: <'), 'the feat skill names the trailer')
  const readme = read('.claude/skills/pinax/README.md')
  assert.match(readme, /loop changes? (?:is|are) judged/i)
  assert.match(readme, /wait(?:s)? for David/)
})

test('a single critical or high finding, red CI run or later defect in a window of five is a regression; findings keep their threshold of 1', () => {
  const w = world('judge-zero')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'ST07')
  const after = [
    ...series(w, 14, 1, head, { severities: { high: 1 } }),
    ...series(w, 14, 1, head, { ciRed: 1 }, 1),
    ...series(w, 14, 3, head, {}, 2),
  ]
  landChange(w, 'ST20', 'crates/pinax-kernel/src/fix.rs', { fixes: after[2] })
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.deepEqual([m.quality.severe.after, m.quality.ci_red.after, m.quality.defects.after, m.quality.findings.after], [0.2, 0.2, 0.2, 0.2])
  assert.deepEqual([...m.regressions].sort(), ['ci_red', 'defects', 'severe'], 'a finding of any severity rises past 1 only')
  assert.equal(m.verdict, 'regressed')
  lineOf(text, '(ST07)', 'regression', 'critical and high')
})

test("the judge's findings count the general reviewer's alone, each other kind's shown apart and never a regression", () => {
  const w = world('judge-general')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  const general = { findings: 1, severities: { low: 1 } }
  series(w, 13, 5, start, { severities: { low: 1 }, byKind: { general } })
  const { head } = landChange(w, 'ST07')
  // After it, the docs and security reviewers were called too: four findings a build, one of them high, all theirs.
  const byKind = { general, docs: { findings: 2, severities: { low: 2 } }, security: { findings: 1, severities: { high: 1 } } }
  series(w, 14, 4, head, { severities: { low: 3, high: 1 }, byKind })
  // One build's report kept no findings by kind: they are read from its review records, which remain.
  series(w, 14, 1, head, { severities: { low: 3, high: 1 } }, 4)
  fs.writeFileSync(
    path.join(w.work, 'tmp', 'loop', 'ST1404', `review-${'a'.repeat(40)}.json`),
    JSON.stringify({
      at: '2026-12-14T04:30:00Z',
      reviews: [
        { kind: 'general', agent: 'g', findings: [{ id: 'R1', severity: 'low', title: 'x' }] },
        { kind: 'docs', agent: 'd', findings: [{ id: 'R2', severity: 'low', title: 'y' }, { id: 'R3', severity: 'low', title: 'z' }] },
        { kind: 'security', agent: 's', findings: [{ id: 'R4', severity: 'high', title: 'w' }] },
      ],
    }),
  )
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.deepEqual([m.quality.findings.before, m.quality.findings.after], [1, 1], 'the general reviewer\'s findings, a build')
  assert.deepEqual([m.quality.severe.before, m.quality.severe.after], [0, 0])
  assert.deepEqual(m.quality.others?.docs, { before: 0, after: 2 })
  assert.deepEqual(m.quality.others?.security, { before: 0, after: 1 })
  assert.deepEqual(m.regressions, [])
  assert.equal(m.verdict, 'held')
  const line = lineOf(text, '(ST07)', 'held')
  assert.ok(line.includes('docs') && line.includes('security') && line.includes('apart'), line)
})

test('the judge sets builds of a size and declared risk against the same before them, each pair a window, judged once each side holds five', () => {
  const w = world('judge-windows')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 11, 5, start, { risk: 'low', dollars: 12 })
  series(w, 12, 5, start, { risk: 'medium', dollars: 20 })
  series(w, 13, 2, start, { risk: 'high', dollars: 30 })
  const { head } = landChange(w, 'ST07')
  // Mixed, the medium builds after it would be set against the low ones before: $21 against a median of $16.
  series(w, 14, 5, head, { risk: 'medium', dollars: 21 })
  series(w, 15, 5, head, { risk: 'low', dollars: 12 })
  series(w, 16, 5, head, { risk: 'high', dollars: 31 })
  const { out, text } = tallied(w)
  const c = changeOf(out, 'ST07')
  assert.deepEqual(Object.keys(c.sizes).sort(), ['M high', 'M low', 'M medium'])
  const medium = c.sizes['M medium']
  assert.deepEqual([medium.before.dollars, medium.after.dollars], [20, 21])
  assert.deepEqual(medium.before.stories, ['ST1200', 'ST1201', 'ST1202', 'ST1203', 'ST1204'])
  assert.equal(medium.verdict, 'held')
  assert.equal(c.sizes['M low'].verdict, 'held')
  // Two high-risk builds before it: too early, never judged against a window that mixes risks.
  const high = c.sizes['M high']
  assert.equal(high.verdict, 'too early')
  assert.deepEqual(high.before.stories, ['ST1300', 'ST1301'])
  const line = lineOf(text, '(ST07)', 'M high', 'too early')
  assert.ok(line.includes('ST1300') && line.includes('ST1600'), `the builds each side holds: ${line}`)
  assert.ok(line.includes('2 before'), line)
})

test('a build from before forecasts is judged in the window of the risk its brief ran at, never a window of its size alone', () => {
  const w = world('judge-brief-risk')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  // Five medium builds whose reports kept no forecast: the risk their brief ran at is in their events, or their report.
  const old = series(w, 11, 5, start, { dollars: 20 })
  old.forEach((story, i) => {
    const file = path.join(w.work, 'tmp', 'loop', story, 'report.json')
    if (i % 2) {
      fs.writeFileSync(path.join(w.work, 'tmp', 'loop', story, 'events.jsonl'), `${JSON.stringify({ step: 'brief', at: '2026-12-11T00:00:00Z', exit: 0, risk: 'medium' })}\n`)
    } else fs.writeFileSync(file, JSON.stringify({ ...JSON.parse(fs.readFileSync(file, 'utf8')), risk: 'medium' }))
  })
  const { head } = landChange(w, 'ST07')
  series(w, 14, 5, head, { risk: 'medium', dollars: 21 })
  const c = changeOf(tallied(w).out, 'ST07')
  assert.deepEqual(Object.keys(c.sizes), ['M medium'])
  assert.deepEqual(c.sizes['M medium'].before.stories, old)
  assert.equal(c.sizes['M medium'].verdict, 'held')
})

test("the judge sets each window's reading before the first write beside its dollars, on each side of a loop change", () => {
  const w = world('judge-reading')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  // A build from before the measure, which records no reading, then five that do.
  series(w, 12, 1, start)
  series(w, 13, 5, start, { reading: { first_write: '2026-12-13T00:10:00Z', requests: 20, context: 30000, facts_bytes: 98000, reread_bytes: 40000 } })
  const { head } = landChange(w, 'ST07')
  series(w, 14, 5, head, { reading: { first_write: '2026-12-14T00:10:00Z', requests: 14, context: 12000, facts_bytes: 30000, reread_bytes: 0 } })
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.equal(m.before.builds, 6)
  assert.deepEqual(m.before.reading, { builds: 5, requests: 20, context: 30000, facts_bytes: 98000, reread_bytes: 40000 }, 'the median of the builds that recorded it')
  assert.deepEqual(m.after.reading, { builds: 5, requests: 14, context: 12000, facts_bytes: 30000, reread_bytes: 0 })
  const line = lineOf(text, 'ST07', 'reading before the first write')
  for (const x of ['30,000', '12,000', '98,000', '40,000']) assert.ok(line.includes(x), `${x} in ${line}`)
  assert.deepEqual(m.regressions, [], 'a measure set beside dollars, never a regression by itself')
})
