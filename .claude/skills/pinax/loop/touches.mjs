// touches.mjs: whether a change touches the loop's paths (the config's loopPaths, the one list the risk table's loop row
// reads too), so scripts/check.d/loop and CI's loop jobs run the loop's tests only then (ST78). Run as the checkout has
// it, with node alone (CI's loop jobs run it before they install anything):
//   node touches.mjs                 from where HEAD left the config's base (their merge-base: another lane's change
//                                    landed since is not this one's), the working tree's changes with it, tracked or
//                                    not: what the full check sees
//   node touches.mjs --since <rev>   the range <rev>..HEAD: a push's, as CI sees it
// Its first line is `run: <why>` or `skip: <why>`, then each loop path the change touches, one a line; it exits 0 when it
// answered and 2 on a wrong argument. Where it cannot tell (no git, a base or a commit it cannot read), it says run:
// nothing is skipped on a guess. Git reports what changed, the loop's own glob matcher (lib.mjs) what is the loop's, as
// for the risk table; a file generated from elsewhere (the config's `generated`: the declaration's table, which
// archcheck's own check keeps fresh) is no change of the loop (P54).
import { config, git, matches } from './lib.mjs'

const args = process.argv.slice(2)
if (!(args.length === 0 || (args.length === 2 && args[0] === '--since' && args[1]))) {
  console.error('usage: touches.mjs [--since <rev>]')
  process.exit(2)
}
const since = args[1] || null
const say = (verdict, why, paths = []) => {
  console.log([`${verdict}: ${why}`, ...paths.map((p) => `  ${p}`)].join('\n'))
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
const against = since ? `since ${since.slice(0, 12)}` : `from where HEAD left ${cfg.base}, with the working tree's changes`
const changed = since
  ? names(git(['diff', '--no-renames', '--name-only', '-z', at, 'HEAD'], { cwd: root, allow: true }))
  : [
      ...names(git(['diff', '--no-renames', '--name-only', '-z', at], { cwd: root, allow: true })),
      ...names(git(['ls-files', '--others', '--exclude-standard', '-z'], { cwd: root, allow: true })),
    ]
const hit = [...new Set(changed)].filter((p) => matches(cfg.loopPaths || [], p) && !matches(cfg.generated || [], p)).sort()
if (hit.length) say('run', `the change touches the loop's paths (the loop config's loopPaths) ${against}:`, hit)
say('skip', `the change touches none of the loop's paths (the loop config's loopPaths) ${against}`)
