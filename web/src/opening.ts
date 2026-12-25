import { listAt, pathAt } from './address'
import { timeOfDay } from './clock'
import type { Answers } from './generated'
import { exchange, theChanges, theChangesSince, theScreen, theScreenSince, theUnlock } from './network'
import { type Kept, type Line, inView, linesOf } from './place'
import { followSessions, forgetTitles, leavePage, readTitles } from './sessions'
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
  opened: number
  shuts: number
}

let seen: Seen = { visits: new Map(), at: 0, lost: null, opened: 0, shuts: 0 }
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

function readAround() {
  void readSide()
  readTitles()
}

function emptyAround() {
  emptySide()
  forgetTitles()
}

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
    if (isShutStore(now)) emptyAround()
    else if (seen.lost) readAround()
    if (isUnlocking(now)) void followTheUnlock()
  })
}

function leave() {
  leavePage()
  const left = current()
  if (!left) return
  const focused = document.activeElement instanceof HTMLElement ? document.activeElement : null
  revise(left.id, { top: scrollY, focused, marked: null, was: null, told: null, kept: null })
  see({ opened: seen.opened + 1 })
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

let writing = false

let showing: Promise<unknown> | null = null

const own = new Map<string, number>()

const ofOthers = (told: Pages) => told.filter(({ path, at }) => own.get(path) !== at)

async function follow(told: Pages | 'own' | null): Promise<void> {
  const open = current()
  const token = keptToken()
  if (!open || !token) return
  await open.opened
  const mine = ++asks
  const shown = current()
  const was = told && shown?.id === open.id ? shown.was : null
  const stood = told === 'own' ? (shown?.now ?? null) : null
  const since = isRead(was) ? { was, stood: isRead(stood) ? stood : null } : null
  const said = await (since ? theScreenSince(token, open.address, since) : theScreen(token, open.address))
  if (said === 'refused') return lose('ended')
  const { now, marked, was: next } = typeof said === 'object' && 'now' in said ? said : { now: said, marked: null, was }
  if (isShutStore(now)) {
    emptyAround()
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
    see({ visits: each((visit) => ({ ...visit, ...nothing })), shuts: seen.shuts + 1 })
    if (isUnlocking(now)) void followTheUnlock()
    return mine !== asks && told ? follow(told) : undefined
  }
  if (told !== 'own' && told && showing) {
    await showing
    return follow(told)
  }
  const isMoved = told && current()?.was !== was
  if (mine !== asks || current()?.id !== open.id || isMoved) return told ? follow(told) : undefined
  const left = pathsShown(current()?.now ?? null).filter((path) => !pathsShown(now).includes(path))
  const others = told === 'own' ? null : told && ofOthers(told)
  revise(open.id, {
    now,
    asOf: timeOfDay(),
    marked,
    was: next ?? was ?? now,
    stale: false,
    told: listAt(open.address) === null ? others && others.filter(({ path }) => !left.includes(path)) : null,
    kept: inView(),
  })
}

export const isWriting = () => writing

async function showOwn(made: { path: string | null; at: number } | null) {
  if (made && made.path !== null) own.set(made.path, made.at)
  see({ visits: each((visit) => ({ ...visit, stale: true })) })
  readAround()
  showing = follow('own').catch(() => {})
  await showing
  showing = null
}

export async function written(write: (token: string) => Promise<Answers['answered'] | 'refused'>, isOfATask: boolean) {
  const token = keptToken()
  if (!token) return 'refused'
  writing = true
  try {
    const answered = await write(token)
    if (typeof answered === 'object' && 'made' in answered) await showOwn(answered.made)
    else if (isOfATask && answered !== 'refused') await showOwn(null)
    return answered
  } finally {
    writing = false
  }
}

let isFollowingAnUnlock = false

async function followTheUnlock() {
  const token = keptToken()
  if (isFollowingAnUnlock || !token) return
  isFollowingAnUnlock = true
  const ended = await theUnlock(token).catch(() => 'refused' as const)
  isFollowingAnUnlock = false
  if (typeof ended === 'string') return lose('ended')
  readAround()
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
        readAround()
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

export const addressNow = () => current()?.address ?? null

export const onVisits = (tell: () => void) => {
  changed = tell
  return () => {
    changed = () => {}
  }
}
