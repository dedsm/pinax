import type { Answers } from './generated'
import { exchange, theDay, thePage } from './network'
import { keepToken, keptToken } from './storage'

export type Shut = 'used' | 'no key' | 'ended' | 'silent'

export type Opened = Answers['screen'] | { shut: Shut } | 'missing'

export interface Visit {
  id: number
  opened: Promise<Opened>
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
  const screen = await (address === DAY ? theDay(token) : thePage(token, address.slice(1)))
  return screen === 'refused' ? shut('ended') : screen
}

const silent = () => shut('silent')

interface Seen {
  visits: ReadonlyMap<number, Visit>
  at: number
}

let seen: Seen = { visits: new Map(), at: 0 }
let made = 0
let changed = () => {}

const visit = (opened: Promise<Opened>, top = 0): Visit => ({ id: made++, opened, top, focused: null })

function show(at: number, next: () => Visit) {
  seen = { at, visits: seen.visits.has(at) ? seen.visits : new Map([...seen.visits, [at, next()]]) }
  changed()
}

function leave() {
  const left = seen.visits.get(seen.at)
  if (!left) return
  left.top = scrollY
  left.focused = document.activeElement instanceof HTMLElement ? document.activeElement : null
}

const keepPlace = () => history.replaceState({ at: seen.at, top: scrollY } satisfies Place, '')

export function go(address: string) {
  leave()
  keepPlace()
  const at = seen.at + 1
  seen = { ...seen, visits: new Map([...seen.visits].filter(([kept]) => kept < at)) }
  history.pushState({ at, top: 0 } satisfies Place, '', address)
  show(at, () => visit(read(address).catch(silent)))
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
    show(to?.at ?? 0, () => visit(read(location.pathname).catch(silent), to?.top))
  })
  const opened = admitted().then((refused) => refused ?? read(location.pathname))
  show(place?.at ?? 0, () => visit(opened.catch(silent), place?.top))
}

export const visitsSeen = () => seen

export const onVisits = (tell: () => void) => {
  changed = tell
  return () => {
    changed = () => {}
  }
}
