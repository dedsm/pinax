import type { Answers, Session } from '../../generated'
import { keptToken } from '../../storage'
import {
  type Line,
  type Size,
  endSession,
  moveSession,
  prepareSession,
  startSession,
  theSessions,
  theTerminal,
  theTitles,
} from './asks'

export interface Shown {
  id: number
  from: string | null
  address: string | null
  why: string | null
  over: boolean
  asked: number
  isLarge: boolean
  last: Session | null
  prepares: boolean
}

type Act = 'end' | 'move' | 'prepare' | 'close'

interface Failure {
  address: string
  act: Act
  why: string
}

export interface Sessions {
  held: Session[] | null
  titles: ReadonlyMap<string, string | undefined>
  unread: ReadonlySet<string>
  mayBeNamed: ReadonlySet<string>
  missing: string | null
  lost: boolean
  shown: Shown | null
  isInFront: boolean
  unstarted: { page: string; why: string } | null
  underway: ReadonlySet<string>
  failure: Failure | null
  width: number | null
}

const NONE: Sessions = {
  held: null,
  titles: new Map(),
  unread: new Set(),
  mayBeNamed: new Set(),
  missing: null,
  lost: false,
  shown: null,
  isInFront: false,
  unstarted: null,
  underway: new Set(),
  failure: null,
  width: null,
}

let seen = NONE
let following: Line | null = null
let forgotten = 0
let made = 0
let namings = 0
let heard: Session[] | null = null
let instead: string | null = null
let isLeft = false
const told = new Set<() => void>()

const isLive = ({ state }: Session) => state !== 'Ended'

function lastOf({ address, last }: Shown, held: Session[] | null) {
  const listed = held?.find((session) => session.address === address)
  if (listed || !held || !last || !isLive(last)) return listed ?? last
  return { ...last, state: 'Ended' as const }
}

function now(changed: Partial<Sessions>) {
  seen = { ...seen, ...changed }
  const { shown, held } = seen
  const last = shown && lastOf(shown, held)
  if (shown && last !== shown.last) seen = { ...seen, shown: { ...shown, last } }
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

export const isOver = ({ shown, lost }: Sessions) =>
  shown !== null && (shown.last ? !isLive(shown.last) : shown.over && shown.why === null && !lost)

export const waitingOf = (held: Session[]) => held.filter(isWaiting).length

const YOUR_DAY = 'Your day'

const NOT_READ = 'A page that cannot be read'

const pageOf = ({ page }: Session) => page ?? ''

const mayTellItsName = ({ page }: Session, { mayBeNamed }: Sessions) => page === null || mayBeNamed.has(page)

export const nameOf = (session: Session, sessions: Sessions) =>
  mayTellItsName(session, sessions) ? session.name : session.program

export function listedAs(session: Session, sessions: Sessions): [called: string, on?: string] {
  const { page, name } = session
  if (page === null) return [name, YOUR_DAY]
  const title = sessions.titles.get(page) || page
  if (!mayTellItsName(session, sessions)) return [title]
  return [name, sessions.unread.has(page) ? NOT_READ : title]
}

export const liveOf = ({ held }: Sessions, page: string) =>
  (held ?? []).filter((session) => pageOf(session) === page && isLive(session))

export const shownOf = ({ shown }: Sessions) => shown?.last ?? null

export const isStarting = ({ shown, missing, lost }: Sessions) =>
  shown !== null && (shown.address === null || (shown.from !== null && missing === null && !lost && !shown.over))

export function isShownOf(sessions: Sessions, page: string) {
  const { shown } = sessions
  if (shown === null) return false
  if (shown.address === null) return shown.from === page
  const session = shownOf(sessions)
  return session ? pageOf(session) === page && isLive(session) : shown.from === page && !isOver(sessions)
}

async function name(held: Session[], isShut = false) {
  const token = keptToken()
  const mine = ++namings
  heard = held
  const open = seen.shown?.last ?? []
  const pages = [...new Set(held.concat(open).flatMap(({ page }) => page ?? []))]
  if (pages.every((page) => seen.titles.has(page))) now({ held, missing: null })
  if (!token || pages.length === 0) return
  const said = await theTitles(token, { pages }).catch(() => 'missing' as const)
  if (mine !== namings) return
  const unsaid = (page: string) => (isShut ? undefined : seen.titles.get(page)) ?? page
  const titled = (page: string) => (typeof said === 'string' ? unsaid(page) : said.titles[page])
  const unread = typeof said === 'string' ? seen.unread : new Set(said.unread)
  const mayBeNamed = new Set(typeof said === 'string' ? [] : pages.filter((page) => !said.private.includes(page)))
  now({ held, missing: null, unread, mayBeNamed, titles: new Map(pages.map((page) => [page, titled(page)])) })
}

export const readTitles = () => void (heard && name(heard))

export const forgetTitles = () => void (heard && name(heard, true))

export function followSessions() {
  const token = keptToken()
  if (!token) return
  const mine = forgotten
  following = theSessions(
    token,
    (said) => {
      if (mine !== forgotten) return
      if ('missing' in said) now({ missing: said.missing })
      else void name(said.sessions)
    },
    () => now({ lost: seen.missing === null }),
  )
}

export function forgetSessions() {
  forgotten++
  namings++
  following?.end()
  following = null
  heard = null
  instead = null
  isLeft = false
  now({ ...NONE, width: seen.width })
}

const opening = (from: string | null, address: string | null, prepares = false): Shown => ({
  id: made++,
  from,
  address,
  why: null,
  over: false,
  asked: 0,
  isLarge: false,
  last: null,
  prepares,
})

const failureLeft = ({ shown, failure }: Sessions) => (failure?.address === shown?.address ? null : failure)

const show = (from: string | null, address: string | null, prepares = false) =>
  now({ shown: opening(from, address, prepares), isInFront: true, unstarted: null, failure: failureLeft(seen) })

export function startFrom(page: string, prepares = false) {
  const open = seen.shown?.address ?? null
  instead = seen.held?.some(({ address }) => address === open) ? open : null
  show(page, null, prepares)
}

export function openSession(address: string) {
  const { shown } = seen
  if (shown?.address === address && !shown.over && shown.why === null)
    now({ shown: { ...shown, asked: shown.asked + 1 }, isInFront: true, unstarted: null })
  else show(null, address)
}

const stand = (isLarge: boolean) => {
  const { shown } = seen
  if (shown) now({ shown: { ...shown, isLarge, asked: shown.asked + 1 }, isInFront: true })
}

export const openLarge = () => stand(true)

export const putBack = () => stand(false)

export function hideSession() {
  isLeft = true
  now({ shown: null, failure: failureLeft(seen) })
}

type Settled = Answers['settled'] | 'refused' | 'missing' | 'silent'

const NOT_TOLD = 'The session was not told'

const NOT_DONE = { end: 'The session was not ended', move: NOT_TOLD, prepare: NOT_TOLD }

function whyNot(act: Act, settled: Settled) {
  if (typeof settled === 'object') return settled.failed
  if (act === 'close' || settled === 'done') return null
  if (settled !== 'missing') return `${NOT_DONE[act]}: \`pinax web\` does not answer.`
  return act === 'end' ? null : `${NOT_TOLD}: it has ended, or the page is gone.`
}

const named = (act: Act, address: string) => `${act} ${address}`

export const isUnderway = ({ shown, underway }: Sessions, act: Act) =>
  shown?.address != null && underway.has(named(act, shown.address))

export const failureOf = ({ shown, failure }: Sessions) =>
  failure !== null && failure.address === shown?.address ? failure : null

async function settle(
  act: Act,
  ask: (token: string, address: string) => Promise<Settled>,
  address = seen.shown?.address,
) {
  if (!address || seen.underway.has(named(act, address))) return false
  const mine = forgotten
  now({ underway: new Set(seen.underway).add(named(act, address)), failure: null })
  const why = whyNot(act, await ask(keptToken() ?? '', address).catch(() => 'silent' as const))
  if (mine !== forgotten) return false
  const underway = new Set(seen.underway)
  underway.delete(named(act, address))
  now({ underway, failure: why === null ? seen.failure : { address, act, why } })
  return why === null
}

export const endShown = () => settle('end', endSession)

export const moveShown = (page: string) => settle('move', (token, address) => moveSession(token, address, page))

const toPrepare = (page: string) =>
  liveOf(seen, page)[0]?.address ?? (isShownOf(seen, page) ? seen.shown?.address : undefined)

export const isToldToPrepare = (page: string) => {
  const address = toPrepare(page)
  return !!address && seen.underway.has(named('prepare', address))
}

const tellToPrepare = (address: string, page: string) =>
  void settle('prepare', (token, at) => prepareSession(token, at, page), address)

export function prepare(page: string) {
  const address = toPrepare(page)
  if (address) {
    openSession(address)
    tellToPrepare(address, page)
  } else if (address === undefined) startFrom(page, true)
  else if (seen.shown) about(seen.shown.id, { prepares: true })
}

export async function closeShown() {
  const { shown, held } = seen
  const isHeld = held?.some(({ address, state }) => address === shown?.address && state === 'Ended')
  if (!shown || !isHeld || failureOf(seen)?.act === 'close') return hideSession()
  if ((await settle('close', endSession)) && seen.shown?.id === shown.id) hideSession()
}

export const widen = (width: number) => now({ width })

export const bringForward = (isInFront: boolean) => now({ isInFront })

export const leavePage = () => {
  if (seen.shown?.isLarge) putBack()
  const { isInFront, unstarted, failure } = seen
  if (isInFront || unstarted || failure) now({ isInFront: false, unstarted: null, failure: null })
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
    const { from, prepares } = seen.shown?.id === shown.id ? seen.shown : shown
    about(shown.id, { address: started.session })
    if (from !== null && prepares) tellToPrepare(started.session, from)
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
