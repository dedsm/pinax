// The build loop's offline tests of `drive/start`, the script that opens a story's build session: `scripts/dev test
// .claude/skills/pinax/test/drive-start.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's, the stand-ins for herdr and the session's Claude Code harness-drive.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { epicJson, world } from './harness.mjs'
import { DEV_SHELL_TOOLS, driven } from './harness-drive.mjs'

test('AC114a: the session runs the loop on a machine whose login shell holds none of the dev shell tools', () => {
  const session = driven(world('drive-tools'), { theme: 'dark' })
  assert.deepEqual(
    session.tools,
    Object.fromEntries(DEV_SHELL_TOOLS.map((t) => [t, 'found'])),
    `the session's shell: ${session.log}`,
  )
  assert.ok(session.ran.includes('node .claude/skills/pinax/loop/loop.mjs next'), `the loop's command ran: ${session.ran}`)
  assert.ok(session.ran.includes('scripts/dev epic next: 0'), `scripts/dev ran: ${session.ran}`)
})

// What the settings a session is handed hold, against what the owner's did: no key the owner lacks, no null, no hooks, every
// plugin of theirs off.
const holdsOnly = (given, owner) => {
  for (const [key, value] of Object.entries(given)) {
    assert.ok(key in owner, `${key}: the owner holds no such key`)
    assert.notEqual(value, null, `${key} is null`)
  }
  assert.ok(!('hooks' in given), 'the owner hooks reach the session')
  assert.ok(Object.values(given.enabledPlugins || {}).every((on) => on === false), 'a plugin of the owner is on')
}

test('AC114b: the settings the session is handed hold the keys the owner holds, never a null, never their hooks', () => {
  const owner = {
    env: { A: '1' },
    idleCompaction: null,
    alwaysThinkingEnabled: false,
    hooks: { SessionStart: [{ hooks: [{ type: 'command', command: 'their hook' }] }] },
    enabledPlugins: { 'easel@somewhere': true },
    theme: 'dark',
  }
  const session = driven(world('drive-keys'), owner)
  holdsOnly(session.settings, owner)
  assert.deepEqual(session.settings.env, { A: '1' })
  assert.equal(session.settings.alwaysThinkingEnabled, false)
  assert.deepEqual(session.settings.enabledPlugins, { 'easel@somewhere': false })
  // The owner's own settings file is not a source the session loads: only the project's, which hold no hooks of theirs.
  const sources = session.argv[session.argv.indexOf('--setting-sources') + 1]
  assert.ok(sources && !sources.split(',').includes('user'), `the session loads settings from ${sources}`)
})

test('ac119d: the session drive/start opens has the installed session hook silenced', () => {
  const session = driven(world('drive-skip'), { theme: 'dark' })
  assert.deepEqual(session.skips, ['SKIP_PINAX_HOOK=1'], "the session's variables")
})

test('AC114b: owner settings without those keys pass none of them', () => {
  const owner = { theme: 'dark', hooks: { Stop: [] } }
  const session = driven(world('drive-none'), owner)
  holdsOnly(session.settings ?? {}, owner)
  for (const key of ['env', 'attribution', 'skipAutoPermissionPrompt', 'alwaysThinkingEnabled', 'idleCompaction', 'modelSettings', 'statusLine']) {
    assert.ok(!(key in (session.settings ?? {})), `${key}: the owner holds none, the session is handed one`)
  }
})

test('AC114b: an owner with no settings file hands the session none', () => {
  const session = driven(world('drive-no-file'), null)
  holdsOnly(session.settings ?? {}, {})
})

test('a session that is not ready in time fails the start, says so, and is sent no prompt', () => {
  const session = driven(world('drive-not-ready'), { theme: 'dark' }, { waitFails: true })
  assert.match(session.failed ?? '', /not ready/)
  assert.equal(session.sent, false, 'a prompt was typed into a session that was not ready')
})

test('AC150f: drive/start prints why the loop refused the start', () => {
  const w = world('drive-refused')
  w.answers({ 'epic.exit': '1', 'epic.json': { ...epicJson('done'), not_ready: ['ST01: status is done, not open', 'ST01: it depends on ST00, which is open'] } })
  const session = driven(w, { theme: 'dark' }, { waitFails: true })
  for (const why of [/status is done, not open/, /it depends on ST00, which is open/]) assert.match(session.failed || '', why, 'each reason the loop gave')
  assert.ok(!session.sent, 'no session started')
})
