import type { Answers, SideWords } from '../../generated'
import { ask } from '../../network'
import { type KeptSide, keepSide, keptSide, keptToken } from '../../storage'

interface Seen {
  words: SideWords | null
  kept: KeptSide
}

const theSide = (token: string) => ask<Answers['side']>('GET', '/api/side', token)

let seen: Seen | null = null
let asks = 0
const followers = new Set<() => void>()

const current = () => (seen ??= { words: null, kept: keptSide() })

function see(next: Partial<Seen>) {
  seen = { ...current(), ...next }
  followers.forEach((tell) => tell())
}

export async function readSide() {
  const token = keptToken()
  if (!token) return
  const mine = ++asks
  const words = await theSide(token).catch(() => null)
  if (mine === asks && words && typeof words !== 'string') see({ words })
}

export function emptySide() {
  asks++
  const { words } = current()
  if (words)
    see({
      words: {
        ...words,
        work: [],
        lists: words.lists.map((list) => ({ ...list, count: null })),
        changed: words.changed && { ...words.changed, count: null },
        newer: null,
      },
    })
  else void readSide()
}

export function hideSide() {
  asks++
  const { words } = current()
  if (words) see({ words: { ...words, work: [], lists: [], changed: null, inbox: null } })
}

export function keep(next: Partial<KeptSide>) {
  const kept = { ...current().kept, ...next }
  keepSide(kept)
  see({ kept })
}

export function keepUnfolded(id: string, unfolded: boolean) {
  const { [id]: _was, ...others } = current().kept.unfolded
  keep({ unfolded: { ...others, [id]: unfolded } })
}

export const sideSeen = current

export const onSide = (tell: () => void) => {
  followers.add(tell)
  return () => void followers.delete(tell)
}
