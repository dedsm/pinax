// touches.mjs: whether a change touches the loop's paths (the config's loopPaths, the one list the risk table's loop row
// reads too), so scripts/check.d/loop and CI's loop job run the loop's tests only then (ST78); and, with --class, the
// change's class (lib.mjs classOf): documents alone (the config's documents) or the loop's own files alone (the config's
// loopOwn), which run no Rust phase and only the checks that read them, so scripts/dev check and CI's check jobs run
// those alone, or all, every check. Run as the checkout has it, with node alone (CI's jobs run it before they install
// anything):
//   node touches.mjs [--class]                 from where HEAD left the config's base (their merge-base: another lane's
//                                              change landed since is not this one's), the working tree's changes with
//                                              it, tracked or not: what the full check sees
//   node touches.mjs [--class] --since <rev>   the range <rev>..HEAD: a push's, as CI sees it (with --class, the
//                                              working tree's changes too)
//   node touches.mjs --files [--since <rev>]   each file the change adds or edits, one a line, the working tree's changes
//                                              with it, none it removes: exit 0, or 1 and why where it cannot tell
//   node touches.mjs --merge                   whether HEAD is a merge whose tree is its second parent's, the pull
//                                              request head whose run passed on that same tree, which CI's jobs run no
//                                              tests again for: `merge: <why>` or `other: <why>`, exit 0 (the checkout
//                                              needs both parents)
// Its first line is `run: <why>` or `skip: <why>`, with --class `documents: <why>`, `loop: <why>` or `all: <why>`, then
// the paths that decided it, one a line: the loop paths the change touches (run the loop's tests), or with --class the
// files outside both classes (all, or every file when it holds both kinds) or the change's files (documents, loop); it
// exits 0 when it answered and 2 on a wrong argument. Where it cannot tell (no git, a base or a commit it cannot read),
// and with --class for a change of no file, it says run (all): nothing is skipped on a guess. Git reports what changed, the loop's own glob matcher (lib.mjs) what is the loop's, as for the risk
// table; a file generated from elsewhere (the config's `generated`: the declaration's table, which archcheck's own check
// keeps fresh) is no change of the loop (P54).
import fs from 'node:fs'
import path from 'node:path'
import { CLASS_WORDS, classOf, config, git, isDocument, isLoopOwn, matches } from './lib.mjs'

const args = process.argv.slice(2)
if (args.length === 1 && args[0] === '--merge') {
  const tree = (rev) => git(['rev-parse', '-q', '--verify', `${rev}^{tree}`], { allow: true })
  const head = tree('HEAD^2')
  console.log(head && head === tree('HEAD') ? "merge: a merge whose tree is its pull request head's" : "other: not a merge whose tree is its pull request head's")
  process.exit(0)
}
const classed = args[0] === '--class'
const listed = args[0] === '--files'
const rest = classed || listed ? args.slice(1) : args
if (!(rest.length === 0 || (rest.length === 2 && rest[0] === '--since' && rest[1]))) {
  console.error('usage: touches.mjs [--class | --files] [--since <rev>] | --merge')
  process.exit(2)
}
const since = rest[1] || null
// A long list is cut: the first paths tell why, the count the rest.
const SHOWN = 20
const say = (said, why, paths = []) => {
  if (listed) {
    console.error(why)
    process.exit(1)
  }
  const verdict = classed ? { run: 'all' }[said] || said : said
  const shown = paths.slice(0, SHOWN).map((p) => `  ${p}`)
  if (paths.length > SHOWN) shown.push(`  and ${paths.length - SHOWN} more`)
  console.log([`${verdict}: ${why}`, ...shown].join('\n'))
  process.exit(0)
}
const names = (args) => {
  const out = git([...args, '-z'], { cwd: root, allow: true })
  if (out === null) say('run', `git ${args.slice(0, 2).join(' ')} failed, so what the change touches cannot be told`)
  return out.split('\0').filter(Boolean)
}

const cfg = config()
const root = git(['rev-parse', '--show-toplevel'], { allow: true })
if (!root) say('run', 'not in a git work tree, so what the change touches cannot be told')
const from = since || cfg.base
const tip = git(['rev-parse', '--verify', '-q', `${from}^{commit}`], { cwd: root, allow: true })
const at = tip && !since ? git(['merge-base', tip, 'HEAD'], { cwd: root, allow: true }) : tip
if (!at) say('run', `${from} cannot be read here (a push's first commit, or a base not fetched), so what the change touches cannot be told`)
const against = since ? `since ${since.slice(0, 12)}${classed ? ", with the working tree's changes" : ''}` : `from where HEAD left ${cfg.base}, with the working tree's changes`
// With --class the working tree's changes always count: a tree CI checks out is clean, and a local check with
// --since must never read an uncommitted change as none.
const changed = since && !classed && !listed
  ? names(['diff', '--no-renames', '--name-only', at, 'HEAD'])
  : [
      ...names(['diff', '--no-renames', '--name-only', at]),
      ...names(['ls-files', '--others', '--exclude-standard']),
    ]
const files = [...new Set(changed)].sort()
if (listed) {
  const there = files.filter((p) => fs.existsSync(path.join(root, p)))
  if (there.length) console.log(there.join('\n'))
  process.exit(0)
}
if (classed) {
  if (!files.length) say('all', `the change touches no file ${against}, so every check runs`)
  const kind = classOf(cfg, files)
  const outside = files.filter((p) => !isDocument(cfg, p) && !isLoopOwn(cfg, p))
  if (outside.length) say('all', `the change touches files outside the documents and the loop's own files (the loop config's documents and loopOwn) ${against}:`, outside)
  if (kind === 'all') say('all', `the change touches documents and the loop's own files, both, ${against}, so every check runs:`, files)
  say(kind, `the change touches ${CLASS_WORDS[kind]} (the loop config's ${kind === 'loop' ? 'loopOwn' : 'documents'}) ${against}:`, files)
}
const hit = files.filter((p) => matches(cfg.loopPaths || [], p) && !matches(cfg.generated || [], p))
if (hit.length) say('run', `the change touches the loop's paths (the loop config's loopPaths) ${against}:`, hit)
say('skip', `the change touches none of the loop's paths (the loop config's loopPaths) ${against}`)
