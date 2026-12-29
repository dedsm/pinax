// epic-problems.mjs: what the epic reader refuses of a change's epics, which the gate asks of HEAD and the landing of the
// head GitHub rebased.
import { launch } from './lib.mjs'

// The problems the epic reader finds in the epics of a change to the specs alone (`scripts/dev epic problems`: the
// tree's, or those of the commit `tip`), each `<epic>: <problem>`, set against those it finds in the base the change sits
// on by the reader's key for each, which stays while the words list what changes elsewhere: one the base has not, in any
// epic, touched by the change or not, refuses it, since the epic it is in could be read for no story until a build
// mended it; one the base has too is named. A reader that gives no list refuses as well: silence is never taken for none.
export const epicProblems = (root, cfg, from, tip = null) => {
  const read = (at) => {
    const done = launch(root, cfg, ['epic', 'problems', ...(at ? ['--at', at] : [])])
    let out = null
    try {
      out = JSON.parse(done.stdout)
    } catch {}
    if (Array.isArray(out?.problems)) return { all: out.problems.map((p) => ({ key: `${p.epic || p.path}: ${p.key || p.problem}`, said: `${p.epic || p.path}: ${p.problem}` })) }
    const said = out?.not_ready?.join('; ') || (done.stderr || '').trim().split('\n').slice(-3).join(' ') || 'nothing'
    return { failed: `the epic reader gave no list of the epics' problems ${at ? `at ${at === from ? 'the base ' : ''}${at.slice(0, 12)}` : 'at HEAD'} (exit ${done.status}: ${said}), so whether the change breaks one is unknown` }
  }
  const [now, before] = [read(tip), read(from)]
  const failed = [now, before].map((r) => r.failed).filter(Boolean)
  if (failed.length) return { refused: failed, added: [], standing: [] }
  const had = new Set(before.all.map((p) => p.key))
  const of = (held) => now.all.filter((p) => had.has(p.key) === held).map((p) => p.said)
  const added = of(false)
  return { refused: added.map((p) => `the change gives an epic a problem the base has not: ${p}`), added, standing: of(true) }
}
