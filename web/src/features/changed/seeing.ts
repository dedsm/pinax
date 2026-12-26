import type { Answers } from '../../generated'
import { ask } from '../../network'
import { WHAT_CHANGED } from '../../shared/address'
import { readSide } from '../../shared/frame/side'
import { inTurn, isHeardAlready, readAgainAt, staleAt } from '../../shared/opening/opening'
import { toTheTitle } from '../../shared/opening/place'
import type { Opened } from '../../shared/opening/visit'
import { keptToken } from '../../storage'

const theSeen = (token: string, seen: Answers['seen']) => ask<Answers['kept']>('POST', '/api/seen', token, seen)

function without(paths: string[], now: Opened | null) {
  if (typeof now !== 'object' || now === null || !('changed' in now)) return now
  const { unseen, ...words } = now.changed
  return { changed: { ...words, unseen: { ...unseen, rows: unseen.rows.filter(({ path }) => !paths.includes(path)) } } }
}

export async function sees(pages: Answers['seen']['pages'], all: boolean) {
  const token = keptToken()
  if (!token) return
  const paths = all ? [] : pages.map(({ path }) => path)
  const listIsStale = () => staleAt(WHAT_CHANGED, (now) => without(paths, now))
  listIsStale()
  const kept = await inTurn(() => theSeen(token, { pages, all }))
  if (typeof kept === 'object' && kept && isHeardAlready(kept.step)) return
  listIsStale()
  void readSide()
  await readAgainAt(WHAT_CHANGED)
}

export function markAllAsSeen(rows: Answers['seen']['pages']) {
  void sees(
    rows.map(({ path, version }) => ({ path, version })),
    true,
  )
  toTheTitle()
}
