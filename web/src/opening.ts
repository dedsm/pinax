import { listAt, pathAt } from './address'
import { timeOfDay } from './clock'
import type { Answers } from './generated'
import { exchange, theChanges, theChangesSince, theScreen, theScreenSince, theUnlock } from './network'
import { type Kept, type Line, inView, linesOf } from './place'
import { followSessions } from './sessions'
import { emptySide, readSide } from './side'
import { keepToken, keptToken } from './storage'

export type Shut = 'used' | 'no key' | 'ended' | 'silent'

type Screen = Answers['screen']

export type Opened = Screen | { shut: Shut } | 'missing'

type Pages = Answers['changes']['pages']

export interface Visit {
  id: number
  address: string
  opened: Promise<Opened>
  now: Opened | null
  asOf: string
  marked: Answers['followed']['marked']
  was: Opened | null
  stale: boolean
  kept: Kept | null
  told: Pages | null
  lines: Line[]
  top: number
  focused: HTMLElement | null
}

interface Place {
  at: number
  top: number
}

export const DAY = '/'

export const addressOf = (path: string) => `/${path.split('/').map(encodeURIComponent).join('/')}`

const shut = (why: Shut): Opened => ({ shut: why })

function takenFromTheAddress() {
  const key = location.hash.slice(1)
  if (key) history.replaceState(history.state, '', location.pathname)
  return key
}

async function admitted(): Promise<Opened | null> {
  const key = takenFromTheAddress()
  if (!key) return null
  const exchanged = await exchange(key)
  if (typeof exchanged === 'string') return shut('used')
  keepToken(exchanged.token)
  return null
}

async function read(address: string): Promise<Opened> {
  const token = keptToken()
  if (!token) return shut('no key')
  const screen = await theScreen(token, address)
  return screen === 'refused' ? shut('ended') : screen
}

const silent = () => shut('silent')

export type Lost = 'ended' | 'unwatched'

interface Seen {
  visits: ReadonlyMap<number, Visit>
  at: number
  lost: Lost | null
}

let seen: Seen = { visits: new Map(), at: 0, lost: null }
let made = 0
let changed = () => {}

const visit = (address: string, opened: Promise<Opened>, top = 0): Visit => ({
  id: made++,
  address,
  opened,
  now: null,
  asOf: '',
  marked: null,
  was: null,
  stale: false,
  kept: null,
  told: null,
  lines: [],
  top,
  focused: null,
})

function see(next: Partial<Seen>) {
  seen = { ...seen, ...next }
  changed()
}

const each = (next: (visit: Visit) => Visit) => new Map([...seen.visits].map(([at, visit]) => [at, next(visit)]))

function lose(why: Lost) {
  if (seen.lost === why) return
  const asOf = timeOfDay()
  const isUpToDate = why === 'ended' && !seen.lost
  see({ lost: why, visits: each((visit) => (isUpToDate && !visit.stale ? { ...visit, asOf } : visit)) })
}

const revise = (id: number, next: Partial<Visit>) =>
  see({ visits: each((visit) => (visit.id === id ? { ...visit, ...next } : visit)) })

const current = () => seen.visits.get(seen.at)

function show(at: number, next: () => Visit) {
  const back = seen.visits.get(at)
  if (back) {
    see({ at })
    if (back.stale && seen.lost !== 'ended') void follow(null)
    else revise(back.id, { was: back.now })
    return
  }
  const shown = next()
  see({ at, visits: new Map([...seen.visits, [at, shown]]) })
  void shown.opened.then((now) => {
    const isWaiting = [...seen.visits.values()].some(({ id, now }) => id === shown.id && now === null)
    if (!isWaiting) return
    revise(shown.id, { now, asOf: timeOfDay(), was: now, stale: isUnlocking(now) })
    if (isShutStore(now)) emptySide()
    else if (seen.lost) void readSide()
    if (isUnlocking(now)) void followTheUnlock()
  })
}

function leave() {
  const left = current()
  if (!left) return
  const focused = document.activeElement instanceof HTMLElement ? document.activeElement : null
  revise(left.id, { top: scrollY, focused, marked: null, was: null, told: null, kept: null })
}

const keepPlace = () => history.replaceState({ at: seen.at, top: scrollY } satisfies Place, '')

export function go(address: string) {
  leave()
  keepPlace()
  const at = seen.at + 1
  see({ visits: new Map([...seen.visits].filter(([kept]) => kept < at)) })
  history.pushState({ at, top: 0 } satisfies Place, '', address)
  show(at, () => visit(address, read(address).catch(silent)))
}

const isRead = (screen: Opened | null): screen is Screen =>
  typeof screen === 'object' && screen !== null && ('day' in screen || 'page' in screen)

const isUnlocking = (screen: Opened | null) => typeof screen === 'object' && screen !== null && 'unlocking' in screen

const isShutStore = (screen: Opened) =>
  typeof screen === 'object' && ('locked' in screen || 'absent' in screen || 'unlocking' in screen)

const pathsShown = (screen: Opened | null) =>
  isRead(screen) && 'day' in screen
    ? [...screen.day.groups, ...screen.day.lists].flatMap(({ rows }) => rows.flatMap(({ path }) => path ?? []))
    : []

let asks = 0

async function follow(told: Pages | null): Promise<void> {
  const open = current()
  const token = keptToken()
  if (!open || !token) return
  await open.opened
  const mine = ++asks
  const was = told && seen.visits.get(seen.at)?.id === open.id ? (current()?.was ?? null) : null
  const said = await (isRead(was) ? theScreenSince(token, open.address, was) : theScreen(token, open.address))
  if (said === 'refused') return lose('ended')
  const { now, marked } = typeof said === 'object' && 'now' in said ? said : { now: said, marked: null }
  if (isShutStore(now)) {
    emptySide()
    const nothing = {
      now,
      asOf: timeOfDay(),
      was: null,
      marked: null,
      told: null,
      kept: null,
      lines: [],
      stale: true,
    }
    see({ visits: each((visit) => ({ ...visit, ...nothing })) })
    if (isUnlocking(now)) void followTheUnlock()
    return mine !== asks && told ? follow(told) : undefined
  }
  const isMoved = told !== null && current()?.was !== was
  if (mine !== asks || current()?.id !== open.id || isMoved) return told ? follow(told) : undefined
  const left = pathsShown(current()?.now ?? null).filter((path) => !pathsShown(now).includes(path))
  revise(open.id, {
    now,
    asOf: timeOfDay(),
    marked,
    was: isRead(was) ? was : now,
    stale: false,
    told: listAt(open.address) === null ? told && told.filter(({ path }) => !left.includes(path)) : null,
    kept: inView(),
  })
}

let isFollowingAnUnlock = false

async function followTheUnlock() {
  const token = keptToken()
  if (isFollowingAnUnlock || !token) return
  isFollowingAnUnlock = true
  const ended = await theUnlock(token).catch(() => 'refused' as const)
  isFollowingAnUnlock = false
  if (typeof ended === 'string') return lose('ended')
  void readSide()
  if (ended)
    return see({
      visits: each((visit) => (isUnlocking(visit.now) ? { ...visit, now: ended, asOf: timeOfDay() } : visit)),
    })
  if (isUnlocking(current()?.now ?? null)) await follow(null).catch(() => lose('ended'))
}

const TRIES = 3

async function followFrom(from: number) {
  const token = keptToken()
  if (!token) return
  let heard = from
  for (let failed = 0; failed < TRIES;) {
    try {
      const told = await theChangesSince(token, heard)
      if (typeof told === 'string') break
      if (told) {
        see({ visits: each((visit) => ({ ...visit, stale: true })) })
        void readSide()
        await follow(told.pages)
        heard = told.at
      }
      failed = 0
    } catch {
      failed += 1
    }
  }
  lose('ended')
}

async function entered(): Promise<Opened> {
  const refused = await admitted()
  if (refused) return refused
  const token = keptToken()
  if (!token) return shut('no key')
  const told = await theChanges(token)
  if (told === 'refused') return shut('ended')
  followSessions()
  void readSide()
  if (told === 'missing') return 'missing'
  if (!told.followed) lose('unwatched')
  void followFrom(told.at)
  return read(location.pathname)
}

export function open() {
  const place = history.state as Place | null
  history.scrollRestoration = 'manual'
  addEventListener('hashchange', () => location.reload())
  addEventListener('pagehide', keepPlace)
  addEventListener('popstate', ({ state }) => {
    if (location.hash) return
    leave()
    const to = state as Place | null
    show(to?.at ?? 0, () => visit(location.pathname, read(location.pathname).catch(silent), to?.top))
  })
  show(place?.at ?? 0, () => visit(location.pathname, entered().catch(silent), place?.top))
}

export function heardOut({ id, address, told, lines }: Visit) {
  if (told) revise(id, { told: null, lines: linesOf(told, address === DAY ? null : pathAt(address), lines) })
}

export const markAsRead = ({ id, now }: Visit) =>
  revise(id, { marked: null, was: now, lines: [], kept: inView(), told: null })

export function showLine({ id, lines }: Visit, line: Line) {
  revise(id, { lines: lines.filter((other) => other !== line) })
  if (!line.mark) return go(addressOf(line.page))
  line.mark.scrollIntoView({ block: 'center' })
  line.mark.querySelector('summary')?.focus({ preventScroll: true })
}

export const visitsSeen = () => seen

export const onVisits = (tell: () => void) => {
  changed = tell
  return () => {
    changed = () => {}
  }
}
