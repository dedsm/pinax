// The build loop's offline tests of the one shape of its records, its one reader of the epics and its one map of the
// tree (ST79, EP16's AC109 to AC111): `scripts/dev test .claude/skills/pinax/test/records.test.mjs`, and every file of
// the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, RERATING, TABLE, world, reportOf, tallied, lineOf, landChange, builtToGate, briefOf } from './harness.mjs'

// The loop's own scripts and its config, as text, each by its name.
const loopFiles = () =>
  Object.fromEntries(
    fs
      .readdirSync(LOOP)
      .filter((n) => /\.(mjs|json)$/.test(n) && n !== 'declaration.json')
      .map((n) => [n, fs.readFileSync(path.join(LOOP, n), 'utf8')]),
  )

test('no reader of the loop takes a record, an id, a folder or a trailer in a shape from before D-012', () => {
  for (const gone of ['.claude/skills/pinax/loop/mapping.mjs', 'scripts/d012-rename.mjs', '.claude/skills/pinax/test/rename.test.mjs']) {
    assert.ok(!fs.existsSync(path.join(CHECKOUT, gone)), `${gone} is gone`)
  }
  for (const [name, text] of Object.entries(loopFiles())) {
    for (const word of ['mapping.mjs', 'Fixes-epic', 'storyIds', 'docs/design/stories', 'result.json', 'recount']) {
      assert.ok(!text.includes(word), `${name} names ${word}`)
    }
  }
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.ok(!cfg.loopPaths.includes('scripts/d012-rename.mjs'), "the loop's paths name no rename script")
})

test('the tally reads each report as it is written: one in an old shape is named and passed over, never mapped or recounted', () => {
  const w = world('old-shapes')
  const at = (m) => `2026-12-10T10:${m}:00Z`
  w.report('ST06', reportOf('ST06', { dollars: 6, at: at('09'), start: at('00'), end: at('08') }))
  // Before D-012: the story an E id under `epic`, its epic an S id under `story`, in records named by the E id.
  const { story: _, ...rest } = reportOf('ST05', { dollars: 5, at: at('19'), start: at('10'), end: at('18') })
  w.report('E05', { ...rest, epic: 'E05', story: 'S1' })
  // Before P32, the span: a report with none, whose usage a recount once read again from its transcripts.
  const { span: __, ...spanless } = reportOf('ST07', { dollars: 7, at: at('29'), start: at('20'), end: at('28') })
  w.report('ST07', spanless)
  // Before the kind: a report that does not say what its run was.
  const { kind: ___, ...kindless } = reportOf('ST08', { dollars: 8, at: at('39'), start: at('30'), end: at('38') })
  w.report('ST08', kindless)
  // A shared copy in the old shape, under its E id.
  const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop', 'reports')
  fs.mkdirSync(shared, { recursive: true })
  fs.writeFileSync(path.join(shared, 'E09.json'), JSON.stringify({ ...rest, epic: 'E09', story: 'S1', at: at('49') }))

  const { out, text } = tallied(w)
  assert.equal(out.runs, 1, `ST06 alone is counted: ${out.line}`)
  assert.match(out.line, /S 1 run \$6\.00/)
  const passed = (out.passed_over || []).map((p) => [path.basename(path.dirname(p.file)) === 'reports' ? path.basename(p.file) : path.basename(path.dirname(p.file)), p.why])
  const named = Object.fromEntries(passed)
  assert.deepEqual(Object.keys(named).sort(), ['E05', 'E09.json', 'ST07', 'ST08'], JSON.stringify(out.passed_over))
  assert.match(named.E05, /D-012/)
  assert.match(named['E09.json'], /D-012/)
  assert.match(named.ST07, /span/)
  assert.match(named.ST08, /kind/)
  lineOf(text, 'passed over', 'E05')
  assert.equal(out.as_written, undefined, 'nothing is counted as written for want of its transcripts')
})

test("a commit's trailer from before D-012 counts for nothing: Fixes-epic: names no defect", () => {
  const w = world('old-trailers')
  landChange(w, 'ST14', 'crates/pinax-kernel/src/a.rs', { fixes: 'ST12' })
  const dir = path.dirname(w.work)
  const other = path.join(dir, 'land-old')
  w.sh(['git', 'clone', '-q', w.remote, other], dir)
  fs.writeFileSync(path.join(other, 'b.rs'), 'old\n')
  w.sh(['git', 'add', 'b.rs'], other)
  w.sh(['git', 'commit', '-q', '-m', 'fix(x): an old fix', '-m', 'Why.', '-m', 'Epic: E15\nFixes-epic: E13'], other)
  w.sh(['git', 'push', '-q', 'origin', 'main'], other)
  w.sh(['git', 'fetch', '-q', 'origin'])
  const { out } = tallied(w)
  assert.deepEqual(out.defects.map((d) => d.fixes), ['ST12'], JSON.stringify(out.defects))
})

test("a general reviewer's re-rating nested under `rerating`, as briefs asked before P29, is no re-rating", () => {
  const w = world('rerating-nested', { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  w.reviewerSaying('g1', briefOf(w.records, 'general'), `Checked.\n\`\`\`json\n${JSON.stringify({ findings: [], rerating: RERATING })}\n\`\`\``)
  const record = w.loop('review', 'record', 'general', 'g1')
  assert.equal(record.status, 1, record.out + record.err)
  assert.match(record.out + record.err, /no re-rating of the size and the risk/)
})

test("no path of Proofhouse's Python project remains in the loop or its config", () => {
  for (const [name, text] of Object.entries(loopFiles())) {
    for (const word of ['pytest', 'ruff', 'precheck', 'advisory', 'story_criteria', 'Touches', 'estimate', '.run/red', '--junitxml']) {
      assert.ok(!text.includes(word), `${name} names ${word}`)
    }
  }
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.equal(cfg.precheck, undefined)
  assert.equal(cfg.epic?.estimates, undefined)
})

test('the loop keeps no map of the tree of its own: its own files are its config loop paths', () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.equal(cfg.domains, undefined, "the config's domains are gone")
  assert.ok(!fs.existsSync(path.join(LOOP, 'domains.mjs')), 'loop/domains.mjs is gone')
  assert.doesNotMatch(fs.readFileSync(path.join(CHECKOUT, 'scripts/check.d/loop'), 'utf8'), /domain/, 'the check holds no file to a domain')
  const w = world('no-domains')
  const domains = w.loop('domains')
  assert.equal(domains.status, 2, 'no domains step')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.equal(JSON.parse(brief.out).domains, undefined, 'no domain sheet in the brief')
})

test("a reviewer's brief gives each context the story declares, with its paths and the stories its reports name built in it", () => {
  const w = world('context-lines', { at: 'tested', declaration: TABLE })
  // A story built before, whose report names the context it declared.
  const before = { ...reportOf('ST00', { start: '2026-12-01T10:00:00Z', end: '2026-12-01T11:00:00Z', at: '2026-12-01T11:00:00Z' }), contexts: ['Kernel'] }
  fs.mkdirSync(path.join(path.dirname(w.records), 'ST00'), { recursive: true })
  fs.writeFileSync(path.join(path.dirname(w.records), 'ST00', 'report.json'), JSON.stringify(before))
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const text = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(text, /^- Context Kernel: crates\/pinax-kernel\/\*\*; 1 past story \(the last: ST00\)\.$/m, text)
  assert.doesNotMatch(text, /^- Context Views/m, 'a context the story does not declare is not given')
  // The story's own report names the contexts it declared, for the next brief to count.
  const report = w.loop('report', '--status', 'stopped')
  assert.equal(report.status, 0, report.err)
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).contexts, ['Kernel'])
})

test("a story's commits are those whose trailer names it, as git's own trailer parser reads it", async () => {
  const { storyCommits } = await import(path.join(LOOP, 'lib.mjs'))
  const w = world('story-commits')
  const base = w.sh(['git', 'rev-parse', 'HEAD'])
  const own = w.commit({ 'crates/pinax-new/src/a.rs': 'pub fn a() {}\n' }, 'feat(new): a')
  // A Story: line in the body, a paragraph after it: no trailer, as git reads one, so no commit of the story's.
  fs.writeFileSync(path.join(w.work, 'crates/pinax-new/src/b.rs'), 'pub fn b() {}\n')
  w.sh(['git', 'add', 'crates/pinax-new/src/b.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'feat(new): b', '-m', 'Story: ST01', '-m', 'A last paragraph that is no trailer.'])
  assert.deepEqual(storyCommits(w.work, 'ST01', `${base}..HEAD`), [own])
  assert.deepEqual(storyCommits(w.work, 'ST0', `${base}..HEAD`), [], 'an id is matched whole')
})
