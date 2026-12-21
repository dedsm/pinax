// The harness's helpers for a story's CI run and its pull request, shared by the test files of ci's fix and of push
// and land (not a test file itself); beside harness.mjs, which holds the brief's per-file bound.
import fs from 'node:fs'
import path from 'node:path'

export const fast = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) }
export const runOf = (id, conclusion) => [{ databaseId: id, name: 'CI', status: 'completed', conclusion, url: `https://ci/${id}` }]
export const headOf = (w) => w.sh(['git', 'rev-parse', 'HEAD'])
export const ciOf = (w) => JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8'))
// A commit of the story's with the trailers given: a fix of its own landed code carries Fixes-story: beside Story:.
export const commitWith = (w, files, subject, trailers) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.', '-m', trailers])
  return headOf(w)
}
export const FIXED = { 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }
export const remoteRev = (w, rev) => w.sh(['git', 'rev-parse', rev], w.remote)
