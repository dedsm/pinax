// The build loop's offline tests of a screen looked at before it lands (EP16's AC127a, AC127c, AC127d, AC127e): the
// pictures a story was approved by, given to its builder; the design reviewer, when it is due and what it is given; its
// findings, each of a picture; and the pictures, which stay on the machine. The harness's `scripts/dev draw` makes a
// picture of its screen's source. `scripts/dev test .claude/skills/pinax/test/design.test.mjs`, and every file of the
// folder in scripts/check.d/loop. And the tree the base is drawn in, which starts as a copy of a compiled `main`.
import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering, claudeCalls } from './harness-claude.mjs'
import { EPIC, RERATING, briefText, buildLines, landStory, nextOf, reviewsBy, world } from './harness.mjs'
import { onBranch, reportsOn } from './harness-records.mjs'
import { CP, lines, until } from './harness-worktrees.mjs'

const GUIDE = 'docs/design/web-app/guide.md'
const DAY = 'web/src/screens/day.tsx'
const PAGE = 'web/src/screens/page.tsx'
const DRAWN = ['day-busy-dark-narrow.png', 'day-busy-light-wide.png', 'page-project-light-wide.png']
const FINDING = { severity: 'medium', title: 'the counts read as body text', where: `${DAY}:1`, why: 'one weight for all of it', picture: 'day-busy-light-wide.png' }
const SCREENS = { [DAY]: 'the day before\n', [PAGE]: 'the page\n' }

// A story that changes the day, over a base that holds the day and the page.
const drawnWorld = (name, { story, base = {}, code = {}, copy } = {}) => world(name, { at: 'gated', story, copy, base: { ...SCREENS, ...base }, code: { [DAY]: 'the day after\n', ...code } })
const draws = (w) => {
  const file = path.join(w.fake, 'draws')
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean).map((l) => l.split(' ')) : []
}
const commitsDrawn = (w) => draws(w).map(([, commit]) => commit).sort()
// The pictures of the app a brief names, by what each holds: its name, the screen's source it was drawn from.
const shown = (w, text) =>
  [...new Set([...text.matchAll(/[^\s`'"()]+\.png/g)].map(([file]) => path.resolve(w.work, file)))]
    .filter((file) => fs.existsSync(file) && fs.readFileSync(file, 'utf8').startsWith('PIXELS'))
    .map((file) => `${path.basename(file)}: ${fs.readFileSync(file, 'utf8').split('\n')[1]}`)
    .sort()
// The reviewers started since the tests reviewer, whose run every world's build begins with.
const runs = (w) => claudeCalls(w.fake).filter((c) => c.kind !== 'tests')
const kindsRun = (w) => runs(w).map((c) => c.kind)
// The reviewers the gate says are due, in the words every step ends with.
const dueIn = (said) => (/no review yet by ([^:;\n]*)/.exec(said)?.[1] || '').split(', ')
const reviewed = (w) =>
  fs
    .readdirSync(w.records)
    .filter((n) => /^review-[0-9a-f]+\.json$/.test(n))
    .flatMap((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')).reviews)

test('ac127a: the brief names each picture a story was approved by, and the guide, to look at before the code', () => {
  const pictures = ['docs/design/web-app/day-light-wide.png', 'docs/design/web-app/day-dark-wide.png']
  const w = world('ac127a-approved', { story: { design: { pictures, approved: '2026-12-24', none: null } } })
  const done = w.loop('brief', 'EP1', 'ST01')
  assert.equal(done.status, 0, done.err)
  const line = done.out.split('\n').find((l) => l.includes(pictures[0])) || ''
  for (const said of [...pictures, GUIDE, '2026-12-24']) assert.ok(line.includes(said), `${said} in: ${line}`)
  assert.match(line, /before/)

  const none = world('ac127a-none', { story: { design: { pictures: [], approved: null, none: 'only a log line changes' } } }).loop('brief', 'EP1', 'ST01')
  assert.equal(none.status, 0, none.err)
  assert.match(none.out, /only a log line changes/)
  const without = world('ac127a-without').loop('brief', 'EP1', 'ST01')
  assert.equal(without.status, 0, without.err)
  assert.ok(!without.out.includes(GUIDE), 'a story with no such field is told of no guide')
})

test('ac127c: the design reviewer is due on what the browser draws and the words it is given, and on nothing else', () => {
  const others = ['web/src/generated.ts', 'web/package.json', 'crates/pinax-web-server/src/lib.rs', 'crates/pinax-web/src/shared/door.rs', 'crates/pinax-cli/src/cmd/day.rs', 'crates/pinax-pages/src/page.rs']
  const kindsOf = (name, files) => {
    const w = world(name, { at: 'tested' })
    w.commit({ ...Object.fromEntries(files.map((f) => [f, 'changed\n'])), 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
    const gate = w.loop('gate')
    assert.equal(gate.status, 0, gate.out + gate.err)
    const kinds = dueIn(gate.out)
    assert.ok(kinds.includes('general'), `the gate says who is due: ${gate.out}`)
    return kinds
  }
  // One world a path: a change once drawn stays the reviewer's.
  const words = ['app', 'page/screen', 'shared/body', 'shared/marks'].map((part) => `crates/pinax-web/src/${part}.rs`)
  const due = [DAY, 'web/src/ui/link.css', ...words, 'crates/pinax-cli/src/cmd/web/mod.rs', 'crates/pinax-cli/src/cmd/web/page/sheet.rs', 'crates/pinax-views/src/day_text/page.rs', 'crates/pinax-views/src/page.rs', 'crates/pinax-views/src/head.rs']
  for (const [i, drawn] of due.entries()) {
    assert.ok(kindsOf(`ac127c-due-${i}`, [drawn, ...others]).includes('design'), drawn)
  }
  assert.ok(!kindsOf('ac127c-not-due', others).includes('design'), 'none of these is drawn')
})

test('ac127c: review run draws the screens at the change and at its base, and briefs the reviewer with both, the guide, the criteria and the approved pictures', () => {
  const pictures = ['docs/design/web-app/day-light-wide.png']
  const w = drawnWorld('ac127c-drawn', { story: { design: { pictures, approved: '2026-12-24', none: null } } })
  assert.deepEqual(nextOf(w).kinds, ['general', 'design'])
  assert.deepEqual(draws(w), [], 'nothing is drawn before the review is run')
  fs.writeFileSync(path.join(w.fake, 'barrier'), 'general\ndesign\n')
  const ran = w.loop('review', 'run')
  assert.equal(ran.status, 0, ran.out + ran.err)
  assert.deepEqual(kindsRun(w).sort(), ['design', 'general'])
  assert.deepEqual(fs.readdirSync(w.fake).filter((n) => n.startsWith('alone-')), [], 'beside the general reviewer')
  const [head, base] = ['HEAD', 'origin/main'].map((at) => w.sh(['git', 'rev-parse', at]))
  assert.deepEqual(commitsDrawn(w), [head, base].sort(), 'each drawn once')
  assert.equal(draws(w).find(([, commit]) => commit === head)[0], w.work, 'the change in its own checkout')
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), head, 'which is left where it was')
  assert.equal(w.sh(['git', 'status', '--porcelain']), '')
  assert.equal(w.sh(['git', 'worktree', 'list']).split('\n').length, 1, 'and no worktree is made')

  const text = briefText(w.records, 'design')
  const both = DRAWN.flatMap((name) => (name.startsWith('day') ? [`${name}: the day after`, `${name}: the day before`] : [`${name}: the page`]))
  assert.deepEqual([...new Set(shown(w, text))], both.sort(), 'the pictures of the change and of its base')
  for (const said of [GUIDE, pictures[0], '2026-12-24', '**AC1** `test`: (ST01) the thing works']) assert.ok(text.includes(said), `${said} in the brief`)
  assert.match(text, /checklist/i)
  const call = runs(w).find((c) => c.kind === 'design')
  assert.ok(call.argv.includes('opus'))
  assert.deepEqual(nextOf(w).kinds, ['closing'], 'both are recorded')
})

test("ac127c: with no approved picture the reviewer is told so, and judges against the base's", () => {
  const w = drawnWorld('ac127c-none')
  const ran = w.loop('review', 'run', 'design')
  assert.equal(ran.status, 0, ran.out + ran.err)
  const line = briefText(w.records, 'design').split('\n').find((l) => /approved/i.test(l) && /\bnone\b|\bno\b/i.test(l)) || ''
  assert.match(line, /base/, `the base's are what it judges against: ${line}`)
})

test('ac127c: a drawing that fails, of the change or of its base, fails the review run with its reason and skips no review', () => {
  for (const [name, world] of [
    ['change', { code: { 'web/broken': 'yes\n' } }],
    ['base', { base: { 'web/broken': 'yes\n' }, code: { 'web/broken': '' } }],
  ]) {
    const w = drawnWorld(`ac127c-fails-${name}`, world)
    const ran = w.loop('review', 'run')
    assert.equal(ran.status, 1, `${name}: ${ran.out}${ran.err}`)
    assert.match(ran.out + ran.err, /the screen harbour declares no state/, name)
    assert.ok(!kindsRun(w).includes('design'), `${name}: no reviewer without its pictures`)
    const next = nextOf(w)
    assert.ok(next.step === 'review' && next.kinds.includes('design'), `${name}: the review is still due: ${next.why}`)
  }
})

test("ac127d: a design finding names its picture, is open until it is answered, and its fix is drawn again for the closing reviewer; ac127e: the pictures stay on the machine", () => {
  const w = drawnWorld('ac127d-finding')
  // A finding of no picture, or of one never drawn, is not recorded: the reviewer is started again.
  const { picture: _, ...bare } = FINDING
  answering(w.fake, 'design', [{ output: { findings: [bare] } }, { output: { findings: [{ ...FINDING, picture: 'harbour-light-wide.png' }] } }])
  const refused = w.loop('review', 'run', 'design')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, /picture/)
  assert.match(refused.out, /harbour-light-wide\.png/)
  assert.ok(!reviewed(w).some((v) => v.kind === 'design'), 'nothing of it is recorded')
  const schema = JSON.parse(runs(w)[0].argv.find((a) => a.startsWith('{"type"')))
  assert.ok(schema.properties.findings.items.required.includes('picture'))

  const said = reviewsBy(w, { general: [], design: [FINDING] })
  assert.match(said, /R1 \(medium\) the counts read as body text .*day-busy-light-wide\.png/)
  assert.equal(reviewed(w).find((v) => v.kind === 'design').findings[0].picture, FINDING.picture)
  assert.match(said, /^ST01: fix: .*R1/m, 'it is open')

  const before = draws(w).length
  const fix = w.commit({ [DAY]: 'the day mended\n' }, 'fix(web): the counts')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  assert.deepEqual(nextOf(w).kinds, ['closing'], 'the closing reviewer alone')
  reviewsBy(w, { closing: [] })
  assert.ok(commitsDrawn(w).includes(fix) && draws(w).length > before, 'the fix is drawn')
  const text = briefText(w.records, 'closing')
  assert.ok(shown(w, text).includes('day-busy-light-wide.png: the day mended'), text)
  assert.match(text, /R1 .*day-busy-light-wide\.png/, 'the finding and its picture')
  assert.ok(text.includes(GUIDE), 'the guide it is judged by')
  assert.match(text, /open the pictures/i, 'the reader is told to look')
  assert.match(text, /what you can show in the code or a picture/)
  assert.match(text, /Approved pictures: none\. .*as it was last looked at/, 'what it is judged against is what it lists')

  for (const step of ['gate', 'ready', 'push']) assert.equal(w.loop(step).status, 0, step)
  landStory(w)
  const t0 = Date.now() + 60000
  w.transcript(buildLines((s) => new Date(t0 + s * 1000).toISOString()))
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.out + done.err)
  const own = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  const [published] = reportsOn(w)
  assert.ok(published, `the report is on the branch: ${done.out}${done.err}`)
  for (const report of [own, published]) {
    assert.deepEqual(report.review.reads.find((r) => r.kind === 'design').severities, { medium: 1 })
    assert.ok(report.usage.roles['reviewer:design'].dollars > 0, 'its cost is a role of its own')
    assert.deepEqual(report.pictures, { count: DRAWN.length, names: DRAWN })
  }
  const kept = fs.readdirSync(w.records, { recursive: true }).filter((f) => f.endsWith('.png')).map((f) => path.basename(f))
  assert.deepEqual([...new Set(kept)].sort(), DRAWN, "the pictures are still in the build's records")
  const branch = onBranch(w)
  assert.ok(!branch.text.includes('PIXELS'), 'no picture is published')
  assert.deepEqual(Object.keys(branch.files).filter((f) => f.endsWith('.png')), [])
  const tally = w.loop('tally')
  assert.equal(tally.status, 0, tally.err)
  assert.match(tally.out, /role reviewer:design/)
})

test('ac127d: a fix that changes nothing drawn draws nothing again', () => {
  const w = drawnWorld('ac127d-undrawn')
  answering(w.fake, 'general', [{ output: { findings: [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }], ...RERATING } }])
  assert.equal(w.loop('review', 'run').status, 0)
  const before = draws(w).length
  assert.equal(before, 2, 'drawn for the design reviewer')
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() { }\n' }, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  reviewsBy(w, { closing: [] })
  assert.equal(draws(w).length, before)
  assert.deepEqual(shown(w, briefText(w.records, 'closing')), [])
  assert.ok(!briefText(w.records, 'closing').includes(GUIDE))
})

test('ac127d: a reason answers a medium design finding, and a rejected high one stops the build as any reviewer\'s', () => {
  const w = drawnWorld('ac127d-rejected')
  reviewsBy(w, { general: [], design: [FINDING, { ...FINDING, severity: 'high', title: 'the page overflows' }] })
  const nextAfter = (id, why) => {
    const done = w.loop('review', 'answer', id, '--reject', why)
    assert.equal(done.status, 0, done.out + done.err)
    return done.out.split('\n').find((l) => /^ST01: \w+: /.test(l)) || ''
  }
  const open = nextAfter('R1', 'the guide asks for one weight here')
  assert.match(open, /^ST01: fix: .*R2/)
  assert.ok(!open.includes('R1'), open)
  assert.match(nextAfter('R2', 'it is as approved'), /^ST01: stop: .*R2/)
})

// A drawn world with `main` compiled beside its checkout, as a build machine holds it: at the commit the change sits on,
// unless `at` names another. Its cp shares blocks, or not, as harness-worktrees.mjs says.
const COMPILED = { 'target/debug/app': 'compiled in main\n', 'web/node_modules/primer/index.js': 'primer\n', 'web/dist/index.html': 'app\n' }
// A source that holds the folder it was compiled in.
const EMBEDS = 'tests/src/here.rs'
const besideMain = (name, { at = 'origin/main', copy } = {}) => {
  const w = drawnWorld(name, { copy, base: { '.gitignore': 'tmp/\n/target\n/web/dist/\n/web/node_modules/\n', [EMBEDS]: 'const HERE: &str = env!("CARGO_MANIFEST_DIR");\n' } })
  const main = path.join(path.dirname(w.work), 'main')
  w.sh(['git', 'worktree', 'add', '-q', '--detach', main, at])
  for (const rel of w.sh(['git', 'ls-files'], main).split('\n')) fs.utimesSync(path.join(main, rel), 1.7e9, 1.7e9)
  for (const [rel, text] of Object.entries({ ...COMPILED, 'target/compiled-at': `${w.sh(['git', 'rev-parse', 'HEAD'], main)}\n` })) {
    fs.mkdirSync(path.dirname(path.join(main, rel)), { recursive: true })
    fs.writeFileSync(path.join(main, rel), text)
  }
  fs.writeFileSync(path.join(w.fake, 'bin', 'cp'), CP, { mode: 0o755 })
  w.env.D = w.fake
  return { ...w, main, tree: path.join(w.work, 'tmp/base') }
}
const lookedAt = (w) => {
  const ran = w.loop('review', 'run', 'design')
  assert.equal(ran.status, 0, ran.out + ran.err)
  w.said = ran.out + ran.err
  return shown(w, briefText(w.records, 'design'))
}
// What was compiled in the base's tree when each of its drawings began.
const startedWith = (w) => draws(w).filter(([tree]) => tree === w.tree).map(([, , made]) => made || '')
const ALL = 'target,web/node_modules,web/dist,'
const mtime = (tree, rel) => fs.statSync(path.join(tree, rel)).mtimeMs
const tracked = (w) => w.sh(['git', 'ls-files'], w.main).split('\n')
const holdsNothing = (w, why) => {
  assert.deepEqual(startedWith(w), [''], why)
  for (const made of ['target', 'web/node_modules', 'web/dist']) assert.ok(!fs.existsSync(path.join(w.tree, made)), `${why}: ${made}`)
}

test("ac232a: where main is compiled at the commit the change sits on, the base is drawn in a tree that starts with its compiled files, its web packages and its sources' times", () => {
  // By origin/main's copy of the loop, as a build runs it.
  const w = besideMain('ac232a', { copy: true })
  lookedAt(w)
  assert.deepEqual(startedWith(w), [ALL], 'before it is drawn')
  assert.match(w.said, /base.* starts as a copy of main/)
  for (const what of ['the change', 'the base']) assert.match(w.said, new RegExp(`${what} .*drawn in \\d+ s`))
  for (const [rel, text] of Object.entries(COMPILED)) assert.equal(fs.readFileSync(path.join(w.tree, rel), 'utf8'), text, rel)
  for (const rel of [...Object.keys(COMPILED), ...tracked(w).filter((f) => f !== EMBEDS)]) assert.equal(mtime(w.tree, rel), mtime(w.main, rel), rel)
  assert.ok(mtime(w.tree, EMBEDS) > mtime(w.tree, 'target/debug/app'), "a source that holds main's folder compiles again")
  assert.equal(w.sh(['git', 'status', '--porcelain'], w.tree), '')
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD'], w.tree), w.sh(['git', 'rev-parse', 'origin/main']))
})

test("ac232a: a later look, at a base that moved, finds the tree as its first one left it: what it compiled, and the times of the sources that did not change", () => {
  const w = besideMain('ac232a-later')
  lookedAt(w)
  fs.writeFileSync(path.join(w.tree, 'target/debug/app'), 'compiled here\n')
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  lookedAt(w)
  assert.deepEqual(startedWith(w), [ALL, ALL])
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD'], w.tree), w.sh(['git', 'rev-parse', 'origin/main']))
  assert.equal(fs.readFileSync(path.join(w.tree, 'target/debug/app'), 'utf8'), 'compiled here\n')
  for (const rel of tracked(w).filter((f) => ![EMBEDS, 'crates/pinax-kernel/src/lib.rs'].includes(f))) assert.equal(mtime(w.tree, rel), mtime(w.main, rel), rel)
})

test('ac232a: main is not compiled while the tree is copied from it', async () => {
  const w = besideMain('ac232a-copying')
  const hold = path.join(w.fake, 'hold-cp')
  fs.writeFileSync(hold, '')
  const look = spawn(process.execPath, [path.join(w.work, '.claude/skills/pinax/loop/loop.mjs'), 'review', 'run', 'design'], { cwd: w.work, env: w.env })
  const over = new Promise((done) => look.on('close', done))
  try {
    await until('the copy', () => lines(path.join(w.fake, 'copies')).length > 0)
    assert.equal(spawnSync('flock', ['-n', path.join(w.work, '.git/pinax-loop/compile-main.lock'), 'true']).status, 1, "compile-main's lock is held")
  } finally {
    fs.rmSync(hold)
  }
  assert.equal(await over, 0)
  assert.deepEqual(startedWith(w), [ALL])
})

test('ac232b: where main is not compiled at that commit, is being compiled or shares no blocks, the tree starts with nothing compiled and nothing half copied, and the pictures are the same', async () => {
  const copied = besideMain('ac232b-copied')
  const pictures = lookedAt(copied)
  assert.deepEqual(startedWith(copied), [ALL], 'what the others are set against starts as a copy')

  for (const [why, plant, at] of [
    ['another commit', () => {}, 'origin/main~1'],
    ['compiled before it came to this commit', (w) => fs.writeFileSync(path.join(w.main, 'target/compiled-at'), `${w.sh(['git', 'rev-parse', 'HEAD~1'], w.main)}\n`)],
    ['no word of what it was compiled at', (w) => fs.rmSync(path.join(w.main, 'target/compiled-at'))],
    ['a change of its own', (w) => fs.writeFileSync(path.join(w.main, DAY), 'the day changed in main\n')],
    // Its packages are copied in part, and then no more can be.
    ['no shared blocks', (w) => fs.writeFileSync(path.join(w.fake, 'no-reflink'), 'node_modules')],
  ]) {
    const w = besideMain(`ac232b-${why.replace(/\W+/g, '-')}`, { at })
    plant(w)
    assert.deepEqual(lookedAt(w), pictures, why)
    holdsNothing(w, why)
    assert.match(w.said, /base.* starts with nothing compiled: .*main/, `the log says why: ${why}`)
    if (why === 'no shared blocks') assert.ok(lines(path.join(w.fake, 'copies')).includes('part'), 'a copy was begun')
  }

  const compiling = besideMain('ac232b-compiling')
  const lock = path.join(compiling.work, '.git/pinax-loop/compile-main.lock')
  fs.mkdirSync(path.dirname(lock), { recursive: true })
  const holder = spawn('flock', [lock, 'sh', '-c', 'echo held; cat'])
  try {
    let said = ''
    holder.stdout.on('data', (b) => (said += b))
    await until('the lock', () => said.includes('held'))
    assert.deepEqual(lookedAt(compiling), pictures)
  } finally {
    holder.stdin.end()
  }
  holdsNothing(compiling, 'being compiled')
})
