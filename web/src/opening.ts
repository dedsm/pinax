import { WHAT_CHANGED, listAt, pathAt, taskAt } from './address'
import { timeOfDay } from './clock'
import type { Answers } from './generated'
import { exchange, theChanges, theChangesSince, theScreen, theScreenSince, theSeen, theUnlock } from './network'
import { forgetNotes } from './notes'
import { type Kept, type Line, goTo, inView, linesOf, toTheTitle } from './place'
import { followSessions, forgetTitles, leavePage, readTitles } from './sessions'
import { emptySide, readSide } from './side'
import { keepToken, keptToken } from './storage'

export type Shut = 'used' | 'no key' | 'ended' | 'silent'

type Screen = Answers['screen']

export type Opened = Screen | { shut: Shut } | 'missing'

type Pages = Answers['changes']['pages']

type Told = Omit<Answers['followed'], 'now'> & { now: Opened }

export interface Visit {
  id: number
  address: string
  opened: Promise<Told>
  now: Opened | null
  asOf: string
  marked: Answers['followed']['marked']
  was: Opened | null
  uncompared: string | null
  hidden: string | null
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

const alone = (now: Opened): Told => ({ now, marked: null, was: null, uncompared: null })

const toldOf = (said: Exclude<Opened, { shut: Shut }> | Answers['followed']): Told =>
  typeof said === 'object' && 'now' in said ? said : alone(said)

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

async function read(address: string): Promise<Told> {
  const token = keptToken()
  if (!token) return alone(shut('no key'))
  const said = await theScreen(token, address)
  return said === 'refused' ? alone(shut('ended')) : toldOf(said)
}

const silent = () => alone(shut('silent'))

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
let seeing: Promise<unknown> = Promise.resolve()
let heard = 0

const visit = (address: string, opened: Promise<Told>, top = 0): Visit => ({
  id: made++,
  address,
  opened,
  now: null,
  asOf: '',
  marked: null,
  was: null,
  uncompared: null,
  hidden: null,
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
  forgetNotes()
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
  void shown.opened.then(({ now, marked, was, uncompared }) => {
    const isWaiting = [...seen.visits.values()].some(({ id, now }) => id === shown.id && now === null)
    if (!isWaiting) return
    revise(shown.id, { now, asOf: timeOfDay(), marked, was: was ?? now, uncompared, stale: isUnlocking(now) })
    if (isShutStore(now)) emptyAround()
    else if (seen.lost) readAround()
    if (isUnlocking(now)) void followTheUnlock()
  })
}

const isPage = (screen: Opened | null) =>
  typeof screen === 'object' && screen !== null && 'page' in screen ? screen.page : null

export const isOfAPage = ({ now }: Visit) => isPage(now)?.is_page ?? false

function versionShown({ address, now }: Visit) {
  const version = isPage(now)?.version ?? null
  return version === null || seen.lost ? null : { path: pathAt(address), version }
}

function without(paths: string[], now: Opened | null) {
  if (typeof now !== 'object' || now === null || !('changed' in now)) return now
  const { unseen, ...words } = now.changed
  return { changed: { ...words, unseen: { ...unseen, rows: unseen.rows.filter(({ path }) => !paths.includes(path)) } } }
}

type Step = Answers['kept']['step']

function isOwn(step: Step): step is NonNullable<Step> {
  if (step === null || step.from > heard) return false
  heard = Math.max(heard, step.to)
  return true
}

async function sees(pages: Answers['seen']['pages'], all: boolean) {
  const token = keptToken()
  if (!token) return
  const paths = all ? [] : pages.map(({ path }) => path)
  const listsAreStale = () =>
    see({
      visits: each((visit) =>
        visit.address === WHAT_CHANGED ? { ...visit, now: without(paths, visit.now), stale: true } : visit,
      ),
    })
  listsAreStale()
  const said = seeing.then(() => theSeen(token, { pages, all })).catch(() => null)
  seeing = said
  const kept = await said
  const before = heard
  if (typeof kept === 'object' && kept && isOwn(kept.step) && heard === before && !seen.lost) return
  listsAreStale()
  void readSide()
  if (current()?.address === WHAT_CHANGED) await follow(null).catch(() => {})
}

export async function markAllAsSeen(rows: Answers['seen']['pages']) {
  const kept = sees(
    rows.map(({ path, version }) => ({ path, version })),
    true,
  )
  toTheTitle()
  await kept
}

function leave() {
  leavePage()
  const left = current()
  if (!left) return null
  const focused = document.activeElement instanceof HTMLElement ? document.activeElement : null
  if (focused instanceof HTMLTextAreaElement) focused.blur()
  const version = versionShown(left)
  revise(left.id, {
    top: scrollY,
    focused,
    marked: null,
    was: null,
    uncompared: null,
    hidden: null,
    told: null,
    kept: null,
  })
  see({ opened: seen.opened + 1 })
  return version
}

const keepPlace = () => history.replaceState({ at: seen.at, top: scrollY } satisfies Place, '')

export function go(address: string) {
  const left = leave()
  keepPlace()
  const at = seen.at + 1
  see({ visits: new Map([...seen.visits].filter(([kept]) => kept < at)) })
  history.pushState({ at, top: 0 } satisfies Place, '', address)
  show(at, () => visit(address, read(address).catch(silent)))
  if (left) void sees([left], false)
}

const isRead = (screen: Opened | null): screen is Screen =>
  typeof screen === 'object' && screen !== null && ('day' in screen || 'page' in screen)

const isMarked = (address: string) => listAt(address) === null && taskAt(address) === null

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

interface Own {
  own: number | null
}

const isOwnChange = (told: Pages | Own | null): told is Own => told !== null && 'own' in told

async function follow(told: Pages | Own | null): Promise<void> {
  const open = current()
  const token = keptToken()
  if (!open || !token) return
  await open.opened
  await seeing
  const mine = ++asks
  const shown = current()
  const was = told && shown?.id === open.id ? shown.was : null
  const stood = shown?.now ?? null
  const at = isOwnChange(told) ? told.own : null
  const since = isRead(was) ? { was, own: at !== null && isRead(stood) ? { stood, at } : null } : null
  const said = await (since ? theScreenSince(token, open.address, since) : theScreen(token, open.address))
  if (said === 'refused') return lose('ended')
  if (told && !isOwnChange(told) && showing) {
    await showing
    return follow(told)
  }
  const { now, marked, was: next, uncompared } = toldOf(said)
  if (isShutStore(now)) {
    emptyAround()
    const nothing = {
      now,
      asOf: timeOfDay(),
      was: null,
      marked: null,
      uncompared: null,
      hidden: null,
      told: null,
      kept: null,
      lines: [],
      stale: true,
    }
    const wasShut = [...seen.visits.values()].every((visit) => visit.now !== null && isShutStore(visit.now))
    see({ visits: each((visit) => ({ ...visit, ...nothing })), shuts: seen.shuts + (wasShut ? 0 : 1) })
    if (isUnlocking(now)) void followTheUnlock()
    return mine !== asks && told ? follow(told) : undefined
  }
  const isMoved = told && current()?.was !== was
  if (mine !== asks || current()?.id !== open.id || isMoved) return told ? follow(told) : undefined
  const left = pathsShown(current()?.now ?? null).filter((path) => !pathsShown(now).includes(path))
  const others = isOwnChange(told) ? null : told
  revise(open.id, {
    now,
    asOf: timeOfDay(),
    marked,
    was: next ?? was ?? now,
    uncompared: since ? (current()?.uncompared ?? null) : uncompared,
    stale: false,
    told: isMarked(open.address) ? others && others.filter(({ path }) => !left.includes(path)) : null,
    kept: inView(),
  })
}

export const isWriting = () => writing

export function notesHeld(path: string) {
  const page = current()?.address === addressOf(path) ? isPage(current()?.now ?? null) : null
  return page && 'sheet' in page.laid ? (page.laid.sheet.meeting?.notes?.text ?? null) : null
}

type Made = Extract<Answers['answered'], { made: unknown }>['made']

async function showOwn(made: Made | null, to: string | null) {
  const step = made ? made.step : { from: heard, to: heard }
  const own = isOwn(step) ? step.to : null
  see({ visits: each((visit) => ({ ...visit, stale: true })) })
  readAround()
  if (to !== null) go(to)
  showing = to === null ? follow({ own }).catch(() => {}) : (current()?.opened ?? null)
  await showing
  showing = null
}

export async function written(
  write: (token: string) => Promise<Answers['answered'] | 'refused'>,
  isOfATask: boolean,
  goesTo: (path: string | null) => string | null,
) {
  const token = keptToken()
  if (!token) return 'refused'
  writing = true
  try {
    const answered = await write(token)
    if (typeof answered === 'object' && 'made' in answered) await showOwn(answered.made, goesTo(answered.made.path))
    else if (isOfATask && answered !== 'refused') await showOwn(null, null)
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
  heard = from
  for (let failed = 0; failed < TRIES;) {
    try {
      const told = await theChangesSince(token, heard)
      if (typeof told === 'string') break
      if (told && told.at > heard) {
        const others = told.pages.filter(({ at }) => at > heard)
        see({ visits: each((visit) => ({ ...visit, stale: true })) })
        readAround()
        await follow(others)
        heard = Math.max(heard, told.at)
      }
      failed = 0
    } catch {
      failed += 1
    }
  }
  lose('ended')
}

async function entered(): Promise<Told> {
  const refused = await admitted()
  if (refused) return alone(refused)
  const token = keptToken()
  if (!token) return alone(shut('no key'))
  const told = await theChanges(token)
  if (told === 'refused') return alone(shut('ended'))
  followSessions()
  void readSide()
  if (told === 'missing') return alone('missing')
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
    const left = leave()
    const to = state as Place | null
    show(to?.at ?? 0, () => visit(location.pathname, read(location.pathname).catch(silent), to?.top))
    if (left) void sees([left], false)
  })
  show(place?.at ?? 0, () => visit(location.pathname, entered().catch(silent), place?.top))
}

export function heardOut(visit: Visit) {
  const { id, address, told, lines } = visit
  if (!told) return
  const found = linesOf(told, address === DAY ? null : pathAt(address), lines)
  revise(id, { told: null, lines: isOfAPage(visit) ? found.filter(({ mark }) => !mark) : found })
}

export function hideSince({ id }: Visit, hidden: string) {
  revise(id, { hidden })
  toTheTitle()
}

export function hideLine({ id, lines }: Visit, line: Line) {
  revise(id, { lines: lines.filter((other) => other !== line) })
  toTheTitle()
}

export const markAsRead = ({ id, now }: Visit) =>
  revise(id, { marked: null, was: now, lines: [], kept: inView(), told: null })

export function showLine({ id, lines }: Visit, line: Line) {
  revise(id, { lines: lines.filter((other) => other !== line) })
  if (!line.mark) return go(addressOf(line.page))
  goTo(line.mark)
}

export const visitsSeen = () => seen

export const addressNow = () => current()?.address ?? null

export const onVisits = (tell: () => void) => {
  changed = tell
  return () => {
    changed = () => {}
  }
}
