import type { Session } from './generated'
import { type Line, type Size, startSession, theTerminal, theSessions, theTitles } from './network'
import { keptToken } from './storage'

export interface Shown {
  id: number
  from: string | null
  address: string | null
  why: string | null
  over: boolean
  asked: number
  last: Session | null
}

export interface Sessions {
  held: Session[] | null
  titles: ReadonlyMap<string, string | undefined>
  missing: string | null
  lost: boolean
  shown: Shown | null
  isInFront: boolean
  unstarted: { page: string; why: string } | null
  width: number | null
}

let seen: Sessions = {
  held: null,
  titles: new Map(),
  missing: null,
  lost: false,
  shown: null,
  isInFront: false,
  unstarted: null,
  width: null,
}
let made = 0
let namings = 0
let heard: Session[] | null = null
let instead: string | null = null
let isLeft = false
const told = new Set<() => void>()

function now(changed: Partial<Sessions>) {
  seen = { ...seen, ...changed }
  const { shown, held } = seen
  const last = held?.find(({ address }) => address === shown?.address)
  if (shown && last && last !== shown.last) seen = { ...seen, shown: { ...shown, last } }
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

const isWaiting = ({ state }: Session) => state === 'Waiting for you'

const isLive = ({ state }: Session) => state !== 'Ended'

export const waitingOf = (held: Session[]) => held.filter(isWaiting).length

export const titleOf = ({ page, name }: Session, titles: Sessions['titles']) =>
  (page !== null && titles.get(page)) || name

export const liveOf = ({ held }: Sessions, page: string) =>
  (held ?? []).filter((session) => session.page === page && isLive(session))

export const shownOf = ({ shown }: Sessions) => shown?.last ?? null

export const isStarting = ({ shown, missing, lost }: Sessions) =>
  shown !== null && (shown.address === null || (shown.from !== null && missing === null && !lost))

export function isShownOf(sessions: Sessions, page: string) {
  const { shown } = sessions
  if (shown === null) return false
  if (shown.address === null) return shown.from === page
  const session = shownOf(sessions)
  return session ? session.page === page && isLive(session) : shown.from === page
}

async function name(held: Session[], isShut = false) {
  const token = keptToken()
  const mine = ++namings
  heard = held
  const pages = [...new Set(held.flatMap(({ page }) => page ?? []))]
  if (pages.every((page) => seen.titles.has(page))) now({ held, missing: null })
  if (!token || pages.length === 0) return
  const said = await theTitles(token, { pages }).catch(() => 'missing' as const)
  if (mine !== namings) return
  const unsaid = (page: string) => (isShut ? undefined : seen.titles.get(page)) ?? page
  const titled = (page: string) => (typeof said === 'string' ? unsaid(page) : said.titles[page])
  now({ held, missing: null, titles: new Map(pages.map((page) => [page, titled(page)])) })
}

export const readTitles = () => void (heard && name(heard))

export const forgetTitles = () => void (heard && name(heard, true))

export function followSessions() {
  const token = keptToken()
  if (!token) return
  theSessions(
    token,
    (said) => ('missing' in said ? now({ missing: said.missing }) : void name(said.sessions)),
    () => now({ lost: seen.missing === null }),
  )
}

const opening = (from: string | null, address: string | null): Shown => ({
  id: made++,
  from,
  address,
  why: null,
  over: false,
  asked: 0,
  last: null,
})

const show = (from: string | null, address: string | null) =>
  now({ shown: opening(from, address), isInFront: true, unstarted: null })

export function startFrom(page: string) {
  instead = seen.shown?.address ?? null
  show(page, null)
}

export function openSession(address: string) {
  const { shown } = seen
  if (shown?.address === address && !shown.over && shown.why === null)
    now({ shown: { ...shown, asked: shown.asked + 1 }, isInFront: true, unstarted: null })
  else show(null, address)
}

export function hideSession() {
  isLeft = true
  now({ shown: null })
}

export const widen = (width: number) => now({ width })

export const bringForward = (isInFront: boolean) => now({ isInFront })

export const leavePage = () => {
  if (seen.isInFront || seen.unstarted) now({ isInFront: false, unstarted: null })
}

function notStarted({ id, from }: Shown, why: string) {
  if (seen.shown?.id !== id || from === null) return
  isLeft = true
  now({
    shown: instead === null ? null : opening(null, instead),
    isInFront: false,
    unstarted: { page: from, why },
  })
}

export function returnFromSession() {
  if (!isLeft) return
  isLeft = false
  if (document.activeElement !== document.body) return
  const controls = [...document.querySelectorAll<HTMLElement>('[data-sessions]')].filter((at) => at.checkVisibility())
  const control = controls.find((at) => at.closest('main')) ?? controls[0]
  control?.focus({ preventScroll: true })
}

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
    if ('failed' in started) return notStarted(shown, started.failed)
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
