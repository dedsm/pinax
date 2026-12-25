import { after } from './clock'
import type { Answers, Changeable, OpenWork, Wanted } from './generated'
import { theChange, theUndo } from './network'
import { isWriting, visitsSeen, written } from './opening'

const ON_ITS_WAY = 300

const PAGES = 2

const UNHEARD = {
  said: 'Pinax did not answer. Run `pinax web` again, open the address it prints, and see there what the page says.',
  undo: null,
}

export interface Line {
  made: boolean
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
}

let seen: Seen = { line: null, saving: false, asked: null }
let changed = () => {}
let from: string | null = null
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
  if (document.activeElement !== document.body || from === null) return
  const page = pageOf(from)
  const places = [...document.querySelectorAll<HTMLElement>('[data-changes]')].filter((at) => at.checkVisibility())
  const near = places.find((at) => pageOf(at.dataset.changes) === page)
  const back = places.find((at) => at.dataset.changes === from) ?? near
  back?.focus({ preventScroll: true })
}

export function isStill(line: Line, { opened, shuts }: Pick<Line, 'opened' | 'shuts'>) {
  return opened - line.opened < PAGES && shuts === line.shuts
}

function say(made: boolean, { said, undo }: Pick<Line, 'said' | 'undo'>) {
  const { opened, shuts } = visitsSeen()
  isLeft = true
  see({ line: { made, said, undo, opened, shuts } })
}

async function make(write: Parameters<typeof written>[0]) {
  if (isWriting()) return
  const soon = after(ON_ITS_WAY, () => see({ saving: true }))
  const answered = await written(write).catch(() => 'refused' as const)
  soon()
  see({ saving: false })
  if (answered === 'refused') say(false, UNHEARD)
  else if (answered !== 'already') {
    if ('made' in answered) say(true, answered.made)
    else say(false, answered.stopped)
  }
}

export function change(place: string, path: string, wanted: Wanted) {
  from = place
  const asked: Answers['change'] = { path, change: wanted }
  void make((token) => theChange(token, asked))
}

export function undo() {
  const { line } = seen
  if (!line?.undo || !isStill(line, visitsSeen())) return
  const { undo } = line
  void make((token) => theUndo(token, { undo }))
}

export function dismiss() {
  isLeft = true
  see({ line: null })
}

export function askFor(of: Asked['of'], place: string, asked: Open) {
  from = place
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
