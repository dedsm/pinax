#!/usr/bin/env node
// scripts/late.mjs <test file>…: of the tests nextest lists on stdin (`cargo nextest list --message-format oneline`: a test
// a line, `<binary id> <name>`), those scripts/dev runs with late answers: every test of the black-box test files given
// (tests/tests/<name>.rs) but those that say they are left out, printed a test a line as read. A test says so in its first
// line, with its reason, `left_out_with_late_answers("<why>")` (tests/src/late.rs), which fails it if it is run so all the
// same; each is named on stderr with that reason.
import fs from 'node:fs'
import path from 'node:path'

const SAYS_SO = /fn (\w+)\(\)\s*\{\s*(?:pinax_spec::)?left_out_with_late_answers\(\s*"((?:[^"\\]|\\.)*)"/g
const leftOut = new Map()
for (const file of process.argv.slice(2)) {
  const said = [...fs.readFileSync(file, 'utf8').matchAll(SAYS_SO)]
  leftOut.set(path.basename(file, '.rs'), new Map(said.map(([, name, why]) => [name, why.replace(/\\\n\s*/g, '').replace(/\\(.)/g, '$1')])))
}
for (const line of fs.readFileSync(0, 'utf8').split('\n')) {
  const [, module, name] = /^\S+ (?:r#)?(\w+)::(\w+)$/.exec(line.trim()) || []
  if (!leftOut.has(module)) continue
  const why = leftOut.get(module).get(name)
  if (why === undefined) console.log(line.trim())
  else console.error(`scripts/dev: left out with late answers: ${module}::${name}: ${why}`)
}
