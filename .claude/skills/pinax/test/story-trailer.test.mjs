// The build loop's offline tests of the message a commit's misplaced Story: line gets: `scripts/dev test
// .claude/skills/pinax/test/story-trailer.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { world } from './harness.mjs'

// A tests commit whose Story: line sits in a paragraph of its own, ahead of the attribution lines: git reads only the last
// paragraph's lines as trailers, so it names no story.
const misplaced = (name) => {
  const w = world(name)
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.write('tests/tests/a.rs', '#[test]\nfn works() {}\n')
  w.sh(['git', 'add', 'tests/tests/a.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'test(kernel): the thing works', '-m', 'Why.', '-m', 'Story: ST01', '-m', 'Co-Authored-By: Someone <someone@example.invalid>'])
  const sha = w.sh(['git', 'rev-parse', '--short=12', 'HEAD'])
  // A later commit with no Story: line at all sits on top: the one that names the line is not the last.
  w.write('tests/tests/b.rs', '#[test]\nfn also_works() {}\n')
  w.sh(['git', 'add', 'tests/tests/b.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'test(kernel): the other thing works'])
  return { w, sha }
}

for (const [name, args] of [
  ['red', ['red']],
  ['next', ['next']],
  ['the gate', ['gate']],
  ['review', ['review', 'run']],
  ['the report', ['report', '--status', 'stopped']],
]) {
  test(`AC114d: ${name} names a Story: line git does not read as a trailer, and how to fix it`, () => {
    const { w, sha } = misplaced(`trailer-${args[0]}`)
    const done = w.loop(...args)
    assert.equal(done.status, 2, done.out + done.err)
    assert.match(done.err, /no story/)
    assert.match(done.err, new RegExp(`${sha}.*"Story: ST01"`), done.err)
    assert.match(done.err, /last paragraph/)
    assert.match(done.err, /--trailer/)
  })
}

test('AC114d: a commit with a Story: trailer git reads names its story, and nothing is said of a trailer', () => {
  const w = world('trailer-read')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n' }, 'test(kernel): the thing works')
  const next = w.loop('next')
  assert.equal(next.status, 0, next.out + next.err)
  assert.doesNotMatch(next.out + next.err, /trailer/)
})
