// touches.mjs: whether a change touches the loop's paths (the config's loopPaths, the one list the risk table's loop row
// reads too), so scripts/check.d/loop and CI's loop jobs run the loop's tests only then (ST78); and, with --documents,
// whether it touches the documents alone (the config's documents, lib.mjs isDocument), so scripts/dev check and CI's
// check jobs run only the checks that read them. Run as the checkout has it, with node alone (CI's jobs run it before
// they install anything):
//   node touches.mjs [--documents]                 from where HEAD left the config's base (their merge-base: another
//                                                  lane's change landed since is not this one's), the working tree's
//                                                  changes with it, tracked or not: what the full check sees
//   node touches.mjs [--documents] --since <rev>   the range <rev>..HEAD: a push's, as CI sees it (with --documents,
//                                                  the working tree's changes too)
// Its first line is `run: <why>` or `skip: <why>`, then the paths that decided it, one a line: the loop paths the change
// touches (run the loop's tests), or with --documents the files outside the documents (run every check), else the
// documents (skip all but the documents' checks); it exits 0 when it answered and 2 on a wrong argument. Where it cannot
// tell (no git, a base or a commit it cannot read), and with --documents for a change of no file, it says run: nothing is
// skipped on a guess. Git reports what changed, the loop's own glob matcher (lib.mjs) what is the loop's, as for the risk
// table; a file generated from elsewhere (the config's `generated`: the declaration's table, which archcheck's own check
// keeps fresh) is no change of the loop (P54).
import { config, git, isDocument, matches } from './lib.mjs'

const args = process.argv.slice(2)
const documents = args[0] === '--documents'
const rest = documents ? args.slice(1) : args
if (!(rest.length === 0 || (rest.length === 2 && rest[0] === '--since' && rest[1]))) {
  console.error('usage: touches.mjs [--documents] [--since <rev>]')
  process.exit(2)
}
const since = rest[1] || null
// A long list is cut: the first paths tell why, the count the rest.
const SHOWN = 20
const say = (verdict, why, paths = []) => {
  const shown = paths.slice(0, SHOWN).map((p) => `  ${p}`)
  if (paths.length > SHOWN) shown.push(`  and ${paths.length - SHOWN} more`)
  console.log([`${verdict}: ${why}`, ...shown].join('\n'))
  process.exit(0)
}
const names = (out) => (out || '').split('\0').filter(Boolean)

const cfg = config()
const root = git(['rev-parse', '--show-toplevel'], { allow: true })
if (!root) say('run', 'not in a git work tree, so what the change touches cannot be told')
const from = since || cfg.base
const tip = git(['rev-parse', '--verify', '-q', `${from}^{commit}`], { cwd: root, allow: true })
const at = tip && !since ? git(['merge-base', tip, 'HEAD'], { cwd: root, allow: true }) : tip
if (!at) say('run', `${from} cannot be read here (a push's first commit, or a base not fetched), so what the change touches cannot be told`)
const against = since ? `since ${since.slice(0, 12)}${documents ? ", with the working tree's changes" : ''}` : `from where HEAD left ${cfg.base}, with the working tree's changes`
// With --documents the working tree's changes always count: a tree CI checks out is clean, and a local check with
// --since must never read an uncommitted change as none.
const changed = since && !documents
  ? names(git(['diff', '--no-renames', '--name-only', '-z', at, 'HEAD'], { cwd: root, allow: true }))
  : [
      ...names(git(['diff', '--no-renames', '--name-only', '-z', at], { cwd: root, allow: true })),
      ...names(git(['ls-files', '--others', '--exclude-standard', '-z'], { cwd: root, allow: true })),
    ]
const files = [...new Set(changed)].sort()
if (documents) {
  if (!files.length) say('run', `the change touches no file ${against}, so every check runs`)
  const others = files.filter((p) => !isDocument(cfg, p))
  if (others.length) say('run', `the change touches files outside the documents (the loop config's documents) ${against}:`, others)
  say('skip', `the change touches documents alone (the loop config's documents) ${against}:`, files)
}
const hit = files.filter((p) => matches(cfg.loopPaths || [], p) && !matches(cfg.generated || [], p))
if (hit.length) say('run', `the change touches the loop's paths (the loop config's loopPaths) ${against}:`, hit)
say('skip', `the change touches none of the loop's paths (the loop config's loopPaths) ${against}`)
