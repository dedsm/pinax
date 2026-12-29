// The harness's reading of what a reviewer's brief says of the change (not a test file itself): the commits it names for its
// reader, and what git shows of them, since no brief prints any of it.
import assert from 'node:assert/strict'

const sectionOf = (text) => {
  const [, said] = /^## The change\n([^]*?)(?=^## )/m.exec(text) || []
  assert.ok(said, `the brief says what the change is: ${text.slice(0, 3000)}`)
  assert.doesNotMatch(text, /^(?:diff --git |@@ |index [0-9a-f]+\.\.|commit [0-9a-f]{7,40}$)/m, 'no brief prints what git shows')
  assert.ok(said.includes('origin/main'), `against the base: ${said}`)
  return said
}
// The commits a brief names for its reader, each with what it says a rebase made of it; none when its reader is given the
// whole branch.
export const readsIn = (text) => {
  const reads = []
  for (const line of sectionOf(text).split('\n')) {
    const [, sha] = /^- ([0-9a-f]{12}) /.exec(line) || []
    if (sha) reads.push({ sha, said: line })
    else if (/^ {2}- /.test(line) && reads.length) reads.at(-1).said += `\n${line}`
  }
  return reads
}
// What git shows of the commits a brief names: what its reader reads.
export const patchesIn = (w, text) => {
  const reads = readsIn(text)
  assert.ok(reads.length, `it names the commits to read: ${sectionOf(text)}`)
  return reads.map(({ sha }) => w.sh(['git', 'show', '--no-renames', '--format=', sha])).join('\n')
}
// That its reader is given the whole branch, no commit named: the branch tells them.
export const readsWhole = (text) => {
  assert.deepEqual(readsIn(text), [])
  assert.match(sectionOf(text), /`git diff origin\/main\.\.\.HEAD`/)
}
