import { after } from './clock'
import { INBOX } from './address'
import type {
  Answers,
  Changeable,
  Filed,
  MeetingAsked,
  NoteWords,
  OpenWork,
  PageNamed,
  ProjectAsked,
  TopicBox,
  Wanted,
} from './generated'
import { theCapture, theChange, theMeeting, theNote, theTask, theUndo } from './network'
import { type Left, focusNear, headingOf, leftBy } from './settling'
import { addressNow, addressOf, isWriting, visitsSeen, written } from './opening'

const ON_ITS_WAY = 300

const PAGES = 2

const UNHEARD = {
  said: 'Pinax did not answer. Run `pinax web` again, open the address it prints, and see there what the page says.',
  undo: null,
}

export interface Line {
  made: boolean
  task: string | null
  inInbox: boolean
  started: string | null
  title: string | null
  said: string
  undo: string | null
  opened: number
  shuts: number
}

export type Open = Changeable & { open: OpenWork }

export const isOpen = (change: Changeable | null): change is Open => change !== null && change.open !== null

export type Note = NoteWords & { mark: string }

type Asked = { shuts: number } & (
  | { of: 'date' | 'step'; change: Open }
  | { of: 'capture'; text: string; about: PageNamed | null }
  | { of: 'project'; note: Note }
  | { of: 'decision'; path: string; title: string }
)

interface Beside {
  place: string
  title: string
  said: string
  shuts: number
}

interface How {
  task?: string
  inInbox?: boolean
  started?: string | null
  asked?: Asked | null
  box?: string
  goesTo?: (path: string | null) => string | null
}

interface Seen {
  line: Line | null
  saving: boolean
  asked: Asked | null
  refused: string | null
  beside: Beside | null
  settled: number
}

let seen: Seen = { line: null, saving: false, asked: null, refused: null, beside: null, settled: 0 }
let changed = () => {}
let from: string | null = null
let meets: string | null = null
let left: Left | null = null
let isLeft = false

function see(next: Partial<Seen>) {
  seen = { ...seen, ...next }
  changed()
}

const PLACE_ENDS = ' '

export const placeOf = (path: string, control: string) => `${control}${PLACE_ENDS}${path}`

const pageOf = (place = '') => place.slice(place.indexOf(PLACE_ENDS))

const placesShown = () =>
  [...document.querySelectorAll<HTMLElement>('[data-changes]')].filter((at) => at.checkVisibility())

export function returnToPlace() {
  if (!isLeft) return
  isLeft = false
  if (document.activeElement !== document.body) return
  if (left) return left.address === addressNow() ? focusNear(left) : undefined
  if (from === null) return
  const page = pageOf(from)
  const places = placesShown()
  const near = places.find((at) => pageOf(at.dataset.changes) === page)
  const back = places.find((at) => at.dataset.changes === from) ?? near
  const title = meets !== null && meets === addressNow() ? headingOf('') : undefined
  ;(back ?? title)?.focus({ preventScroll: true })
}

export function isStill(line: Line, { opened, shuts }: Pick<Line, 'opened' | 'shuts'>) {
  return opened - line.opened < PAGES && shuts === line.shuts
}

const nameOf = (task: string | null, isShown: boolean) => (task !== null && isShown ? `: ${task}` : '')

const titled = (isUnsure: boolean, name: string) =>
  `${isUnsure ? 'This may not have been done' : 'Nothing was changed'}${name}`

function say({ said, undo, ...how }: Omit<Line, 'opened' | 'shuts'>) {
  const { opened, shuts } = visitsSeen()
  isLeft = true
  see({ line: { ...how, said, undo, opened, shuts } })
}

export const isAsked = (asked: Asked | null, shuts: number): asked is Asked =>
  asked !== null && (asked.of === 'capture' || asked.shuts === shuts)

function stays(how: How, title: string, { said, undo }: { said: string; undo: string | null }) {
  const { task = null, started = null, asked, box } = how
  const { shuts } = visitsSeen()
  if (box !== undefined && undo === null && placesShown().some((at) => at.dataset.changes === box))
    see({ beside: { place: box, title, said, shuts } })
  else if (asked && seen.asked === asked && isAsked(asked, shuts)) see({ refused: said })
  else say({ made: false, task, inInbox: false, started, title, said, undo })
}

function shut({ asked }: How) {
  if (asked && seen.asked === asked) see({ asked: null, refused: null })
}

async function make(write: Parameters<typeof written>[0], how: How): Promise<boolean> {
  const { task = null, inInbox = false, goesTo = () => null } = how
  if (isWriting()) return false
  const { shuts } = visitsSeen()
  see({ refused: null, beside: null })
  const soon = after(ON_ITS_WAY, () => see({ saving: true }))
  const answered = await written(write, task !== null, goesTo).catch(() => 'refused' as const)
  soon()
  see({ saving: false })
  const isShown = shuts === visitsSeen().shuts
  const name = nameOf(task, isShown)
  if (answered === 'refused') {
    stays(how, titled(task !== null, name), UNHEARD)
    return false
  }
  if (answered !== 'already' && 'stopped' in answered) {
    stays(how, titled(answered.stopped.unsure, name), answered.stopped)
    return false
  }
  shut(how)
  if (answered === 'already' || !isShown) {
    settle()
    return true
  }
  const { said, undo, path } = answered.made
  const started = goesTo(path) === null ? null : path
  say({ made: true, task, inInbox, started, title: null, said, undo })
  return true
}

function settle() {
  isLeft = true
  see({ settled: seen.settled + 1 })
}

export function finishTask(row: Element | null, id: string, text: string) {
  if (isWriting()) return
  left = leftBy(addressNow(), row)
  void make((token) => theTask(token, { done: id }), { task: text })
}

export function change(place: string, path: string, wanted: Wanted) {
  from = place
  meets = null
  left = null
  const asked: Answers['change'] = { path, change: wanted }
  void make((token) => theChange(token, asked), {})
}

function meet(place: string, asked: MeetingAsked, how: How) {
  from = place
  meets = addressNow()
  left = null
  return make((token) => theMeeting(token, asked), how)
}

export const addTopic = (place: string, { path, on }: TopicBox, topic: string) =>
  meet(place, { path, change: { adds: { topic, on } } }, { box: place })

export const tickPlace = (path: string, topic: string) => placeOf(path, `tick:${encodeURIComponent(topic)}`)

export const tickTopic = (path: string, topic: string, to: boolean) =>
  void meet(tickPlace(path, topic), { path, change: { ticks: { topic, to } } }, {})

export function decide(what: string, why: string) {
  const { asked } = seen
  if (asked?.of !== 'decision' || from === null) return
  void meet(from, { path: asked.path, change: { decides: { what, why } } }, { asked })
}

export function askToDecide(place: string, path: string, title: string) {
  from = place
  meets = null
  left = null
  see({ asked: { of: 'decision', path, title, shuts: visitsSeen().shuts }, refused: null })
}

export function undo() {
  const { line } = seen
  if (!line?.undo || !isStill(line, visitsSeen())) return
  const { undo, task, started } = line
  const goesTo = () => (started !== null && addressNow() === addressOf(started) ? INBOX : null)
  void make((token) => theUndo(token, { undo }), { task: task ?? undefined, started, goesTo })
}

export function dismiss() {
  isLeft = true
  see({ line: null })
}

export function askFor(of: 'date' | 'step', place: string, asked: Open) {
  from = place
  meets = null
  left = null
  see({ refused: null, asked: { of, change: asked, shuts: visitsSeen().shuts } })
}

export function askToCapture(text: string, about: PageNamed | null) {
  from = null
  left = null
  see({ asked: { of: 'capture', text, about, shuts: visitsSeen().shuts }, refused: null })
}

export function capture(text: string, about: PageNamed | null) {
  const asked: Answers['capture'] = { text, about: about?.path ?? null }
  void make((token) => theCapture(token, asked), { inInbox: true, asked: seen.asked })
}

function file({ path, mark }: Note, filed: Filed, how: How) {
  void make((token) => theNote(token, { path, mark, filed }), how)
}

export function fileNote(row: Element | null, note: Note, filed: Filed) {
  if (isWriting()) return
  left = leftBy(addressNow(), row)
  file(note, filed, {})
}

export function askToStart(row: Element | null, note: Note) {
  left = leftBy(addressNow(), row)
  see({ asked: { of: 'project', note, shuts: visitsSeen().shuts }, refused: null })
}

export function start(note: Note, project: ProjectAsked) {
  file(note, { project }, { asked: seen.asked, goesTo: (path) => path && addressOf(path) })
}

function answer(wanted: (open: OpenWork) => Wanted) {
  const { asked } = seen
  leave()
  if (asked && 'change' in asked && from !== null) change(from, asked.change.path, wanted(asked.change.open))
}

export const moveTo = (due: string | null) => answer((open) => ({ due: { was: open.due, to: due } }))

export const stepTo = (next: string | null) => answer(({ step }) => ({ step: { was: step, to: next } }))

export const finish = () => answer(({ standing, step }) => ({ finish: { was: standing, step } }))

export function leave() {
  isLeft = true
  see({ asked: null, refused: null })
}

export const changingSeen = () => seen

const listeners = new Set<() => void>()

export const onChanging = (tell: () => void) => {
  listeners.add(tell)
  changed = () => listeners.forEach((listener) => listener())
  return () => void listeners.delete(tell)
}
