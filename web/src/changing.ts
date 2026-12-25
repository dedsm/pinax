import { after } from './clock'
import type { Answers, Changeable, OpenWork, Wanted } from './generated'
import { theChange, theTask, theUndo } from './network'
import { type Left, focusNear, leftBy } from './settling'
import { addressNow, isWriting, visitsSeen, written } from './opening'

const ON_ITS_WAY = 300

const PAGES = 2

const UNHEARD = {
  said: 'Pinax did not answer. Run `pinax web` again, open the address it prints, and see there what the page says.',
  undo: null,
}

export interface Line {
  made: boolean
  task: string | null
  title: string | null
  said: string
  undo: string | null
  opened: number
  shuts: number
}

export type Open = Changeable & { open: OpenWork }

export const isOpen = (change: Changeable | null): change is Open => change !== null && change.open !== null

interface Asked {
  of: 'date' | 'step'
  change: Open
  shuts: number
}

interface Seen {
  line: Line | null
  saving: boolean
  asked: Asked | null
  settled: number
}

let seen: Seen = { line: null, saving: false, asked: null, settled: 0 }
let changed = () => {}
let from: string | null = null
let left: Left | null = null
let isLeft = false

function see(next: Partial<Seen>) {
  seen = { ...seen, ...next }
  changed()
}

const PLACE_ENDS = ' '

export const placeOf = (path: string, control: string) => `${control}${PLACE_ENDS}${path}`

const pageOf = (place = '') => place.slice(place.indexOf(PLACE_ENDS))

export function returnToPlace() {
  if (!isLeft) return
  isLeft = false
  if (document.activeElement !== document.body) return
  if (left) return left.address === addressNow() ? focusNear(left) : undefined
  if (from === null) return
  const page = pageOf(from)
  const places = [...document.querySelectorAll<HTMLElement>('[data-changes]')].filter((at) => at.checkVisibility())
  const near = places.find((at) => pageOf(at.dataset.changes) === page)
  const back = places.find((at) => at.dataset.changes === from) ?? near
  back?.focus({ preventScroll: true })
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

async function make(write: Parameters<typeof written>[0], task: string | null) {
  if (isWriting()) return
  const { shuts } = visitsSeen()
  const soon = after(ON_ITS_WAY, () => see({ saving: true }))
  const answered = await written(write, task !== null).catch(() => 'refused' as const)
  soon()
  see({ saving: false })
  const isShown = shuts === visitsSeen().shuts
  const name = nameOf(task, isShown)
  if (answered === 'refused') say({ made: false, task, title: titled(task !== null, name), ...UNHEARD })
  else if (answered === 'already' || ('made' in answered && !isShown)) settle()
  else if ('made' in answered) say({ made: true, task, title: null, ...answered.made })
  else say({ made: false, task, title: titled(answered.stopped.unsure, name), ...answered.stopped })
}

function settle() {
  isLeft = true
  see({ settled: seen.settled + 1 })
}

export function finishTask(row: Element | null, id: string, text: string) {
  if (isWriting()) return
  left = leftBy(addressNow(), row)
  void make((token) => theTask(token, { done: id }), text)
}

export function change(place: string, path: string, wanted: Wanted) {
  from = place
  left = null
  const asked: Answers['change'] = { path, change: wanted }
  void make((token) => theChange(token, asked), null)
}

export function undo() {
  const { line } = seen
  if (!line?.undo || !isStill(line, visitsSeen())) return
  const { undo, task } = line
  void make((token) => theUndo(token, { undo }), task)
}

export function dismiss() {
  isLeft = true
  see({ line: null })
}

export function askFor(of: Asked['of'], place: string, asked: Open) {
  from = place
  left = null
  see({ asked: { of, change: asked, shuts: visitsSeen().shuts } })
}

function answer(wanted: (open: OpenWork) => Wanted) {
  const { asked } = seen
  leave()
  if (asked && from !== null) change(from, asked.change.path, wanted(asked.change.open))
}

export const moveTo = (due: string | null) => answer((open) => ({ due: { was: open.due, to: due } }))

export const stepTo = (next: string | null) => answer(({ step }) => ({ step: { was: step, to: next } }))

export const finish = () => answer(({ standing, step }) => ({ finish: { was: standing, step } }))

export function leave() {
  isLeft = true
  see({ asked: null })
}

export const changingSeen = () => seen

const listeners = new Set<() => void>()

export const onChanging = (tell: () => void) => {
  listeners.add(tell)
  changed = () => listeners.forEach((listener) => listener())
  return () => void listeners.delete(tell)
}
