// The build loop's offline tests of D-012's rename (ST67, EP16 AC59 to AC63): the large unit is an epic (EPn) holding
// its stories (STnn), the loop speaks those words, and what was written before the rename is read through one mapping,
// never rewritten: `scripts/dev test .claude/skills/pinax/test/rename.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import {
  BASE,
  CHECKOUT,
  LOOP,
  OLD_STORY,
  OLD_STORY_PATH,
  RED,
  RERATING,
  assessed,
  briefOf,
  changeOf,
  epicJson,
  landChange,
  nextOf,
  proposalsOf,
  proposer,
  series,
  tallied,
  world,
} from './harness.mjs'

// The loop's one module of the mapping, loaded inside each test, so a loop without it fails the test that asks.
const mapping = async () => {
  try {
    return await import(path.join(LOOP, 'mapping.mjs'))
  } catch (e) {
    assert.fail(`the loop's mapping module (${path.join(LOOP, 'mapping.mjs')}) loads: ${e.message}`)
  }
}

test('the mapping reads an old id or trailer as its new one, and a new one as itself', async () => {
  const m = await mapping()
  assert.equal(m.storyId('E12'), 'ST12', 'Enn is STnn')
  assert.equal(m.storyId('E01'), 'ST01')
  assert.equal(m.storyId('ST12'), 'ST12')
  assert.equal(m.storyId('spec-0123456789ab'), 'spec-0123456789ab', 'a change to the specs keeps its id')
  assert.equal(m.epicId('S6'), 'EP6', 'Sn is EPn')
  assert.equal(m.epicId('S16'), 'EP16')
  assert.equal(m.epicId('EP16'), 'EP16')
  assert.equal(m.storyIn('feat(x): a thing\n\nWhy.\n\nEpic: E12\n'), 'ST12', 'Epic: E12 is Story: ST12')
  assert.equal(m.storyIn('feat(x): a thing\n\nWhy.\n\nStory: ST12\n'), 'ST12')
  assert.equal(m.storyIn('chore: none\n\nWhy.\n'), null)
  assert.deepEqual(m.fixesIn('fix(x): y\n\nWhy.\n\nEpic: E14\nFixes-epic: E12\n'), ['ST12'], 'Fixes-epic: E12 is Fixes-story: ST12')
  assert.deepEqual(m.fixesIn('fix(x): y\n\nWhy.\n\nStory: ST14\nFixes-story: ST12\n'), ['ST12'])
})

test("no file of the loop but the mapping spells an old trailer, and the rename script takes the mapping's", () => {
  const own = fs.readdirSync(LOOP).filter((n) => n.endsWith('.mjs') && n !== 'mapping.mjs')
  for (const name of own) {
    const text = fs.readFileSync(path.join(LOOP, name), 'utf8')
    for (const word of ['Fixes-epic', 'Epic:']) assert.ok(!text.includes(word), `${name} spells ${word}: only mapping.mjs holds the mapping`)
  }
  const cfg = fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')
  assert.ok(!cfg.includes('Fixes-epic') && !cfg.includes('Fixes-story'), "the config keeps no trailer of its own: the mapping's is the one")
  const script = path.join(CHECKOUT, 'scripts/d012-rename.mjs')
  assert.ok(fs.existsSync(script), 'the rename script is committed with the change')
  assert.match(fs.readFileSync(script, 'utf8'), /from '\.\.\/\.claude\/skills\/pinax\/loop\/mapping\.mjs'/, 'the rename script derives from the mapping')
})

test('brief takes the new ids and keeps the run under its ST id, its records naming its story and its epic', () => {
  const w = world('rename-brief')
  const said = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(said.status, 0, said.err)
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')
  assert.match(calls, /^epic EP1 --story ST01$/m, `the reader is asked for the epic and its story: ${calls}`)
  const record = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp/loop/ST01/brief.json'), 'utf8'))
  assert.equal(record.story.id, 'ST01', 'the story it builds, by its ST id')
  assert.equal(record.epic, 'EP1', 'the epic that holds it, by its EP id')
  assert.equal(record.epic_path, 'docs/design/epics/ep01-a.md')
  assert.ok(!fs.existsSync(path.join(w.work, 'tmp/loop/E01')), 'nothing under an old id')
  const next = nextOf(w)
  assert.equal(next.story, 'ST01')
  assert.match(next.why, /with the Story: trailer/, next.why)
})

test('retro decide accepts a proposal into an ST id', () => {
  const w = world('rename-decide')
  assert.equal(w.loop('retro', 'record', proposer(w, 'p1', [assessed('A fact for the builder', ['.claude/skills/pinax/skills/retro/SKILL.md'])])).status, 0)
  const [p] = proposalsOf(w)
  const done = w.loop('retro', 'decide', p.id, '--accept', 'ST05')
  assert.equal(done.status, 0, done.err)
  const [decided] = proposalsOf(w)
  assert.equal(decided.state, 'accepted')
  assert.equal(decided.story, 'ST05', 'accepted into its story')
  assert.ok(!('epic' in decided), 'no epic field for a story')
  assert.match(done.out, /into ST05/)
})

// One world's history, written in the old words or the new: builds before and after a loop change, a fix of landed
// code, a proposal accepted into the change.
const history = (name, old) => {
  const w = world(name)
  const id = (n) => (old ? `E${n}` : `ST${n}`)
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start, { dollars: 12, minutes: 60, old })
  fs.mkdirSync(path.join(w.work, 'docs/design'), { recursive: true })
  const proposal = { id: 'P1', title: 'Trim the brief', state: 'accepted', ...(old ? { epic: id('07') } : { story: id('07') }), ...assessed('Trim the brief', []) }
  proposal.state = 'accepted'
  fs.writeFileSync(path.join(w.work, 'docs/design/proposals.json'), JSON.stringify({ about: 'x', proposals: [proposal] }))
  const { head } = landChange(w, id('07'), undefined, { old })
  const after = series(w, 14, 5, head, { dollars: 16, minutes: 80, old })
  landChange(w, id('20'), 'crates/pinax-kernel/src/fix.rs', { fixes: after[0], old })
  if (old) {
    // One report kept only in the clone's shared copies, under its old id, as a gone worktree leaves it.
    const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop', 'reports')
    fs.mkdirSync(shared, { recursive: true })
    const dir = path.join(w.work, 'tmp/loop', after[4])
    fs.copyFileSync(path.join(dir, 'report.json'), path.join(shared, `${after[4]}--session-1.json`))
    fs.rmSync(dir, { recursive: true })
  }
  return tallied(w).out
}
// What the tally counts, its commits and paths aside: the builds, each loop change judged, the defects.
const counted = (out) => ({
  landed: out.landed,
  changes: (out.changes || []).map((c) => ({
    stories: c.stories,
    proposals: c.proposals,
    sizes: Object.fromEntries(
      Object.entries(c.sizes).map(([k, s]) => [k, { before: s.before, after: s.after, verdict: s.verdict, regressions: s.regressions, quality: s.quality, expectations: s.expectations }]),
    ),
  })),
  defects: (out.defects || []).map((d) => [d.story, d.fixes]),
})

test('the tally over history written in the old words counts the same as over the new, each keyed by its ST id', () => {
  const before = counted(history('rename-history-old', true))
  const after = counted(history('rename-history-new', false))
  assert.deepEqual(before, after, 'the same builds, costs, verdicts and defects, before the rename and after it')
  assert.equal(before.landed, 10)
  const change = before.changes.find((c) => c.stories.includes('ST07'))
  assert.ok(change, `the change landed with Epic: E07 is ST07's: ${JSON.stringify(before.changes)}`)
  assert.deepEqual(change.proposals, ['P1'], 'the proposal accepted into E07 is accepted into ST07')
  assert.deepEqual(change.sizes.M.after.stories, ['ST1400', 'ST1401', 'ST1402', 'ST1403', 'ST1404'], 'old reports, the shared copy among them, read as their ST ids')
  assert.deepEqual(before.defects, [['ST20', 'ST1400']], 'Fixes-epic: E1400 is Fixes-story: ST1400')
})

// The old brief record of E01, as the loop wrote it before the rename, from the planted story at the base.
const oldBrief = (w) => ({
  story: 'S1',
  story_path: OLD_STORY_PATH,
  epic: { ...epicJson().story, id: 'E01' },
  criteria: [{ label: 'AC1', tag: 'test', text: '(E01) the thing works' }],
  done_commands: ['scripts/dev test tests/tests/a.rs', 'scripts/dev check'],
  contexts: ['Kernel'],
  domains: [],
  gaps: [],
  declared: { size: 'S', size_reason: 'one small behaviour in one crate', risk: 'low', risk_reason: 'it adds one function and publishes nothing' },
  risk: { level: 'low', declared: 'low', reason: 'it adds one function and publishes nothing', diff: 'low', spec: null, triggers: [] },
  models: { builder: { model: 'opus', effort: 'medium' }, reviewers: [{ kind: 'general', model: 'opus' }] },
  loop: { source: 'origin/main', commit: w.sh(['git', 'rev-parse', 'origin/main']), digest: 'old' },
  at: new Date(Date.now() - 60000).toISOString(),
})

test('a build begun in the old words is found, gated, reviewed, pushed and reported as its ST id by the renamed loop', () => {
  const w = world('rename-crossing')
  // The base still holds the old layout: the story under docs/design/stories/, its epic E01.
  fs.rmSync(path.join(w.work, 'docs/design/epics'), { recursive: true })
  w.write(OLD_STORY_PATH, OLD_STORY)
  w.sh(['git', 'add', '-A', 'docs'])
  w.sh(['git', 'commit', '-q', '-m', 'docs: the specs before the rename'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  // The run's records and its tests commit, as the loop wrote them before the rename.
  const old = path.join(w.work, 'tmp/loop/E01')
  fs.mkdirSync(old, { recursive: true })
  fs.writeFileSync(path.join(old, 'brief.json'), JSON.stringify(oldBrief(w), null, 2))
  fs.writeFileSync(path.join(old, 'events.jsonl'), `${JSON.stringify({ step: 'brief', at: oldBrief(w).at, end: oldBrief(w).at, exit: 0, risk: 'low', session: 'session-1' })}\n`)
  const commitOld = (files, subject) => {
    for (const [rel, text] of Object.entries(files)) w.write(rel, text)
    w.sh(['git', 'add', ...Object.keys(files)])
    w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.', '-m', 'Epic: E01'])
  }
  commitOld({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')

  let next = nextOf(w)
  assert.equal(next.story, 'ST01', `the run is ST01's: ${JSON.stringify(next)}`)
  assert.equal(next.step, 'red', JSON.stringify(next))
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.ok(fs.readdirSync(old).some((n) => /^red-[0-9a-f]{40}\.json$/.test(n)), 'its proof kept with its records, where they are')
  assert.ok(!fs.existsSync(path.join(w.work, 'tmp/loop/ST01')), 'no second records folder')
  w.answers({ 'test.exit': '0' })

  commitOld({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  const open = w.loop('gate')
  assert.equal(open.status, 1, open.out + open.err)
  assert.match(open.out + open.err, /ST01 is not marked done in its epic/, 'its section found at HEAD, in the old layout, by its old heading')
  commitOld({ [OLD_STORY_PATH]: OLD_STORY.replace('**Status**: open', '**Status**: done') }, 'docs(story): E01 is done')
  const gated = w.loop('gate')
  assert.equal(gated.status, 0, gated.out + gated.err)
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')
  assert.match(calls, /^test tests\/tests\/a\.rs$/m, `the done check its old brief named ran: ${calls}`)

  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const brief = briefOf(old, 'general')
  assert.match(fs.readFileSync(brief, 'utf8'), /^# Review of ST01: A thing \(general\)$/m)
  w.reviewer('a1', brief, [], RERATING)
  const recorded = w.loop('review', 'record', 'general', 'a1')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.equal(w.loop('ready').status, 0)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const reported = w.loop('report', '--status', 'landed', '--json')
  assert.equal(reported.status, 0, reported.out + reported.err)
  const report = JSON.parse(fs.readFileSync(path.join(old, 'report.json'), 'utf8'))
  assert.equal(report.story, 'ST01', 'reported as ST01')
  assert.equal(report.epic, 'EP1', 'in its epic EP1')
  next = nextOf(w)
  assert.equal(next.step, 'done', JSON.stringify(next))
  assert.match(next.why, /^ST01 landed/, next.why)
})

// A tree in the old words, as the specs and the living documents stood before the rename.
const PLANTED = {
  'docs/design/stories/index.md': '# Stories\n\nEach story is one file here.\n\n## Format\n\n- `## Epics`: one `### <epic id>: <title>` per epic, built in order; an epic is a vertical slice. A story holds an epic or more, and E01 is the first.\n',
  'docs/design/stories/_template.md': '# S<n>: <title>\n\n## Epics\n\n### E<nn>: <title>\n',
  'docs/design/stories/s01-a.md': '# S1: A story\n\n## Acceptance criteria\n\n- **AC1** `test`: (E01) The epic works, as S1 asks.\n\n## Epics\n\n### E01: A thing\n\n- **Depends on**: none\n',
  'docs/design/stories/s16-build-loop.md':
    '# S16: The build loop\n\n## Acceptance criteria\n\n- **AC59** `check`: (E67) The specs are read from `docs/design/epics/`, one file per epic (today\'s\n  story), as S16 says.\n- **AC2** `check`: (E66) An epic of S16 depends on E65.\n\n## Epics\n\n### E66: The one before\n\n- **Depends on**: E65\n\n### E67: Loop XV: stories become epics and epics stories\n\nThe large unit becomes an **epic**, EP1 to EP16, and an old `E12` is `ST12`, an old `S6` is `EP6`.\n\n- **Size**: M: a loop epic split only by what it risks\n- **Depends on**: E66\n\n## Reference\n\nE58 and E59 port it.\n',
  // A file that keeps its name through the rename, and a spec that names it.
  'tests/tests/story.rs': '// The reader\'s test.\n',
  'docs/design/stories/s02-b.md': '# S2: B\n\nThe epics are read by the story reader, tested by `tests/tests/story.rs`.\n',
  'AGENTS.md': '# Rules\n\nCommit with `Epic: <id>`, and a fix names `Fixes-epic: <that epic>`; `scripts/dev story <story | next> [--epic <id>]` reads `docs/design/stories/`.\n',
  'docs/design/decisions/d-012-epics-hold-stories.md': '# D-012\n\nAn old `E12` is `ST12`; the story S6 is the epic EP6.\n',
  'docs/design/proposals.json': '{"proposals": [{"id": "P1", "title": "The story S1", "state": "accepted", "epic": "E07"}]}\n',
  'docs/design/architecture/glossary.md': '# Glossary\n\nA page\'s milestones (E21) are its dated story points.\n',
}
const tree = (root) =>
  Object.fromEntries(
    (function walk(dir) {
      return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(dir, e.name)) : [path.join(dir, e.name)]))
    })(root)
      .map((f) => [path.relative(root, f), fs.readFileSync(f, 'utf8')])
      .sort(),
  )
const rename = (root) => spawnSync(process.execPath, [path.join(CHECKOUT, 'scripts/d012-rename.mjs'), root], { encoding: 'utf8' })

test('the rename script renames the living documents, leaves history and the rename story prose as written, and refuses a second run', () => {
  const root = path.join(BASE, 'rename-script')
  fs.rmSync(root, { recursive: true, force: true })
  for (const [rel, text] of Object.entries(PLANTED)) {
    fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true })
    fs.writeFileSync(path.join(root, rel), text)
  }
  const done = rename(root)
  assert.equal(done.status, 0, done.stdout + done.stderr)
  const t = tree(root)
  assert.ok(!Object.keys(t).some((f) => f.startsWith('docs/design/stories/')), `the specs moved: ${Object.keys(t)}`)
  assert.equal(t['docs/design/epics/ep01-a.md'], '# EP1: An epic\n\n## Acceptance criteria\n\n- **AC1** `test`: (ST01) The story works, as EP1 asks.\n\n## Stories\n\n### ST01: A thing\n\n- **Depends on**: none\n')
  assert.equal(t['docs/design/epics/index.md'], '# Epics\n\nEach epic is one file here.\n\n## Format\n\n- `## Stories`: one `### <story id>: <title>` per story, built in order; a story is a vertical slice. An epic holds a story or more, and ST01 is the first.\n')
  assert.equal(t['docs/design/epics/ep02-b.md'], '# EP2: B\n\nThe stories are read by the epic reader, tested by `tests/tests/story.rs`.\n', 'a path to a file that keeps its name stays as written')
  assert.equal(t['tests/tests/story.rs'], "// The reader's test.\n")
  assert.equal(t['docs/design/epics/_template.md'], '# EP<n>: <title>\n\n## Stories\n\n### ST<nn>: <title>\n')
  const loop = t['docs/design/epics/ep16-build-loop.md']
  assert.ok(loop.startsWith('# EP16: The build loop\n'), loop)
  assert.ok(loop.includes("- **AC59** `check`: (ST67) The specs are read from `docs/design/epics/`, one file per epic (today's\n  story), as S16 says.\n"), `the rename story's criterion keeps its prose, its tag renamed: ${loop}`)
  assert.ok(loop.includes('- **AC2** `check`: (ST66) A story of EP16 depends on ST65.\n'), loop)
  assert.ok(loop.includes('### ST67: Loop XV: stories become epics and epics stories\n\nThe large unit becomes an **epic**, EP1 to EP16, and an old `E12` is `ST12`, an old `S6` is `EP6`.\n'), `its heading's id renamed, its prose as written: ${loop}`)
  assert.ok(loop.includes('- **Size**: M: a loop epic split only by what it risks\n- **Depends on**: ST66\n'), `its fields' ids renamed, their words as written: ${loop}`)
  assert.ok(loop.includes('### ST66: The one before\n\n- **Depends on**: ST65\n'), loop)
  assert.ok(loop.includes('ST58 and ST59 port it.'), loop)
  assert.equal(t['AGENTS.md'], '# Rules\n\nCommit with `Story: <id>`, and a fix names `Fixes-story: <that story>`; `scripts/dev epic <epic | next> [--story <id>]` reads `docs/design/epics/`.\n')
  assert.equal(t['docs/design/architecture/glossary.md'], "# Glossary\n\nA page's milestones (ST21) are its dated story points.\n", "the glossary's ids alone")
  for (const kept of ['docs/design/decisions/d-012-epics-hold-stories.md', 'docs/design/proposals.json']) assert.equal(t[kept], PLANTED[kept], `${kept} stays as written`)

  const again = rename(root)
  assert.equal(again.status, 2, `a second run refuses: ${again.stdout}${again.stderr}`)
  assert.match(again.stderr, /already/)
  assert.deepEqual(tree(root), t, 'and changes nothing')
})

test("the checkout's specs are the epics under docs/design/epics, ST67's criteria tagged by it, and the script refuses to run on it again", () => {
  assert.ok(!fs.existsSync(path.join(CHECKOUT, 'docs/design/stories')), 'docs/design/stories is gone')
  const loop = fs.readFileSync(path.join(CHECKOUT, 'docs/design/epics/ep16-build-loop.md'), 'utf8')
  assert.match(loop, /^# EP16: /m)
  assert.match(loop, /^## Stories$/m)
  assert.match(loop, /^### ST67: /m)
  const tags = ['AC59', 'AC60', 'AC61', 'AC62', 'AC63', 'AC64'].map((ac) => loop.match(new RegExp(`^- \\*\\*${ac}\\*\\* \`\\w+\`: \\((\\w+)\\)`, 'm'))?.[1])
  assert.deepEqual(tags, Array(6).fill('ST67'), "ST67's criteria are tagged by it")
  // A copy of the specs and AGENTS.md, so a script that would run changes nothing here.
  const copy = path.join(BASE, 'rename-checkout')
  fs.rmSync(copy, { recursive: true, force: true })
  fs.cpSync(path.join(CHECKOUT, 'docs'), path.join(copy, 'docs'), { recursive: true })
  fs.copyFileSync(path.join(CHECKOUT, 'AGENTS.md'), path.join(copy, 'AGENTS.md'))
  const before = tree(copy)
  const again = rename(copy)
  assert.equal(again.status, 2, again.stdout + again.stderr)
  assert.deepEqual(tree(copy), before)
})
