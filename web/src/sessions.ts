import type { Session } from './generated'
import { type Line, type Size, startSession, theTerminal, theSessions } from './network'
import { keptToken } from './storage'

export interface Shown {
  id: number
  from: string | null
  address: string | null
  why: string | null
  over: boolean
}

export interface Sessions {
  held: Session[] | null
  missing: string | null
  lost: boolean
  shown: Shown | null
}

let seen: Sessions = { held: null, missing: null, lost: false, shown: null }
let made = 0
const told = new Set<() => void>()

function now(changed: Partial<Sessions>) {
  seen = { ...seen, ...changed }
  told.forEach((tell) => tell())
}

function about(id: number, changed: Partial<Shown>) {
  if (seen.shown?.id === id) now({ shown: { ...seen.shown, ...changed } })
}

export const sessionsSeen = () => seen

export const onSessions = (tell: () => void) => {
  told.add(tell)
  return () => told.delete(tell)
}

export function followSessions() {
  const token = keptToken()
  if (!token) return
  theSessions(
    token,
    (said) => ('missing' in said ? now({ missing: said.missing }) : now({ held: said.sessions, missing: null })),
    () => now({ lost: seen.missing === null }),
  )
}

const show = (from: string | null, address: string | null) =>
  now({ shown: { id: made++, from, address, why: null, over: false } })

export const startFrom = (page: string) => show(page, null)

export const openSession = (address: string) => show(null, address)

export const hideSession = () => now({ shown: null })

const NOT_STARTED = 'No session was started: `pinax web` does not answer, or the page is gone.'

async function addressOf({ from, address }: Shown, token: string, size: Size) {
  if (from === null || address !== null) return { session: address ?? '' }
  const started = await startSession(token, from, size).catch(() => 'missing' as const)
  return typeof started === 'string' ? { failed: NOT_STARTED } : started
}

export function join(shown: Shown, size: Size, drawn: (bytes: ArrayBuffer) => void, whole: () => void): Line {
  const token = keptToken() ?? ''
  const waiting: Parameters<Line['say']>[0][] = []
  let line: Line | null = null
  let left = false
  void addressOf(shown, token, size).then((started) => {
    if ('failed' in started) return about(shown.id, { why: started.failed })
    about(shown.id, { address: started.session })
    if (left) return
    const opened = theTerminal(
      token,
      started.session,
      size,
      (said) => {
        if (typeof said === 'string') about(shown.id, { why: said })
        else if (said.byteLength) drawn(said)
        else whole()
      },
      () => about(shown.id, { over: true }),
    )
    waiting.splice(0).forEach(opened.say)
    line = opened
  })
  return {
    say: (said) => (line ? line.say(said) : waiting.push(said)),
    end: () => {
      left = true
      line?.end()
    },
  }
}
