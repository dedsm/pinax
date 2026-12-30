import { after } from '../../clock'
import type { Answers } from '../../generated'
import { write } from '../../network'
import { addressOf } from '../address'
import type { Follower } from '../opening/offers'
import { addressNow, isShownAlone, isWriting, visitsSeen, written } from '../opening/opening'
import { type Left, focusNear, headingOf, leftBy } from './settling'

const ON_ITS_WAY = 300

const PAGES = 2

const UNHEARD = {
  said: 'Pinax did not answer. Run `pinax web` again, open the address it prints, and see there what the page says.',
  detail: null,
  undo: null,
}

export interface Stopping {
  said: string
  detail: string | null
}

export interface Draft {
  path: string
  place: string
  title: (isUnsure: boolean) => string
  saved: () => void
  met: (theirs: string) => void
  isUnsaved: () => boolean
  isBoxToCome: () => boolean
}

interface Shows {
  address: string
  name: string
}

interface Made {
  path: string
  backTo: string
}

export interface Line extends Stopping {
  made: boolean
  task: string | null
  shows: Shows | null
  leads: Made | null
  draft: Draft | null
  title: string | null
  opens: string | null
  undo: string | null
  opened: number
  shuts: number
}

export interface Boxes {}

export type Asked<Of extends keyof Boxes = keyof Boxes> = {
  [One in Of]: {
    of: One
    given: Boxes[One]
    place: string | null
    shuts: number
    outlasts: boolean
    left?: () => void
  }
}[Of]

interface Beside extends Stopping {
  place: string
  title: string
  shuts: number
  draft: Draft | null
}

export interface How {
  task?: string
  shows?: Shows
  leads?: Made | null
  backTo?: string
  opens?: boolean
  instead?: string
  meets?: string | null
  asked?: Asked
  box?: string
  draft?: Draft
  goesTo?: (path: string | null) => string | null
}

export type Write = Parameters<typeof written>[0]

interface Seen {
  line: Line | null
  saving: boolean
  keeping: boolean
  asked: Asked | null
  refused: Stopping | null
  beside: Beside | null
  settled: number
}

let seen: Seen = { line: null, saving: false, keeping: false, asked: null, refused: null, beside: null, settled: 0 }
let changed = () => {}
let from: string | null = null
let instead: string | null = null
let meets: string | null = null
let left: Left | null = null
let isLeft = false
let underWay: Promise<unknown> = Promise.resolve()
let draftsUnderWay: Promise<void> | null = null

function see(next: Partial<Seen>) {
  seen = { ...seen, ...next }
  changed()
}

const PLACE_ENDS = ' '

export const placeOf = (path: string, control: string) => `${control}${PLACE_ENDS}${path}`

const pageOf = (place = '') => place.slice(place.indexOf(PLACE_ENDS))

const placesShown = () =>
  [...document.querySelectorAll<HTMLElement>('[data-changes]')].filter((at) => at.checkVisibility())

export const isFocused = (place: string) =>
  placesShown().some((at) => at === document.activeElement && at.dataset.changes === place)

export function returnToPlace() {
  if (!isLeft) return
  isLeft = false
  if (document.activeElement !== document.body) return
  if (left) return left.address === addressNow() ? focusNear(left) : undefined
  if (from === null) return
  const page = pageOf(from)
  const places = placesShown()
  const near = places.find((at) => pageOf(at.dataset.changes) === page)
  const standing = (place: string | null) => places.find((at) => at.dataset.changes === place)
  const back = standing(from) ?? standing(instead) ?? near
  const title = meets !== null && meets === addressNow() ? headingOf('') : undefined
  ;(back ?? title)?.focus({ preventScroll: true })
}

export function isStill(line: Line, { opened, shuts }: Pick<Line, 'opened' | 'shuts'>) {
  return opened - line.opened < PAGES && shuts === line.shuts
}

const nameOf = (task: string | null, isShown: boolean) => (task !== null && isShown ? `: ${task}` : '')

const titled = (isUnsure: boolean, name: string) =>
  `${isUnsure ? 'This may not have been done' : 'Nothing was changed'}${name}`

function say(line: Omit<Line, 'opened' | 'shuts'>) {
  const { opened, shuts } = visitsSeen()
  isLeft = line.draft === null
  see({ line: { ...line, opened, shuts } })
}

export const isAsked = (asked: Asked | null, shuts: number): asked is Asked =>
  asked !== null && (asked.outlasts || asked.shuts === shuts)

export function askedNow<Of extends keyof Boxes>(of: Of): Asked<Of> | null {
  const { asked } = seen
  return asked?.of === of ? (asked as Asked<Of>) : null
}

type Undoable = Stopping & { undo: string | null }

function tellAtTheFoot(how: How, title: string, { said, detail, undo }: Undoable) {
  const { task = null, leads = null } = how
  say({ made: false, task, shows: null, leads, draft: null, title, opens: null, said, detail, undo })
}

const isInItsBox = (box: string) => placesShown().some((at) => at.dataset.changes === box)

const isOnItsPage = (draft: Draft, since: number) =>
  addressNow() === addressOf(draft.path) && since === visitsSeen().shuts

const isBoxToCome = (draft: Draft) => visitsSeen().lost !== 'ended' && draft.isBoxToCome()

const isToComeBack = (draft: Draft, since: number) => isOnItsPage(draft, since) && isBoxToCome(draft)

function stays(how: How, since: number, title: string, stopping: Undoable) {
  const { asked, box, draft } = how
  const { said, detail, undo } = stopping
  const { shuts } = visitsSeen()
  if (box !== undefined && undo === null && (isInItsBox(box) || (draft && isToComeBack(draft, since))))
    see({ beside: { place: box, title, said, detail, shuts, draft: draft ?? null } })
  else if (asked && seen.asked === asked && isAsked(asked, shuts)) see({ refused: { said, detail } })
  else tellAtTheFoot(how, title, stopping)
}

function tellWhatNoBoxTold() {
  const { beside } = seen
  if (!beside?.draft || isInItsBox(beside.place) || !isOnItsPage(beside.draft, beside.shuts)) return
  see({ beside: null })
  tellAtTheFoot({}, beside.title, { ...beside, undo: null })
}

export function tellOnceNoBoxComes() {
  const { beside } = seen
  if (beside?.draft && !isBoxToCome(beside.draft)) tellWhatNoBoxTold()
}

function shut({ asked }: How) {
  if (asked && seen.asked === asked) see({ asked: null, refused: null })
}

const isBusy = () => isWriting() && draftsUnderWay === null

async function make(write: Write, how: How): Promise<boolean> {
  const { turns } = visitsSeen()
  while (draftsUnderWay) await draftsUnderWay
  if (isWriting()) return false
  const made = makes(write, how, turns)
  underWay = made
  return made
}

function settleUnsaid(answered: Awaited<ReturnType<typeof written>>, draft: Draft | undefined) {
  const isMade = answered === 'already' || (answered !== 'refused' && 'made' in answered)
  if (isMade) draft?.saved()
  else if (answered !== 'refused' && answered.stopped.notes !== null) draft?.met(answered.stopped.notes)
  return isMade
}

async function makes(write: Write, how: How, turns: number): Promise<boolean> {
  const { task = null, shows = null, backTo, draft } = how
  const goesTo = how.goesTo ?? ((path: string | null) => (backTo !== undefined && path ? addressOf(path) : null))
  const { shuts } = visitsSeen()
  const alone = how.asked === undefined ? draft : undefined
  see({ refused: null, beside: draft === undefined && seen.beside?.draft ? seen.beside : null })
  const soon = after(ON_ITS_WAY, () => see(alone ? { keeping: true } : { saving: true }))
  const answered = await written(write, task !== null, goesTo).catch(() => 'refused' as const)
  soon()
  see({ saving: false, keeping: false })
  if (turns !== visitsSeen().turns) return settleUnsaid(answered, draft)
  const isShown = shuts === visitsSeen().shuts
  const name = nameOf(task, isShown)
  if (answered === 'refused') {
    stays(how, shuts, alone ? alone.title(true) : titled(task !== null, name), UNHEARD)
    return false
  }
  if (answered !== 'already' && 'stopped' in answered) {
    const { stopped } = answered
    if (draft === undefined || stopped.notes === null)
      stays(how, shuts, alone ? alone.title(false) : titled(false, name), stopped)
    else {
      draft.met(stopped.notes)
      shut(how)
      stays({ box: draft.place, draft }, shuts, draft.title(false), stopped)
    }
    return false
  }
  draft?.saved()
  shut(how)
  if (answered === 'already' || !isShown) {
    settle()
    return true
  }
  const { said, undo, path } = answered.made
  const leads = backTo !== undefined && path !== null ? { path, backTo } : null
  const opens = how.opens ? path : null
  say({ made: true, task, shows, leads, draft: alone ?? null, title: null, opens, said, detail: null, undo })
  return true
}

function settle() {
  isLeft = true
  see({ settled: seen.settled + 1 })
}

export function save(place: string, write: Write, how: How = {}) {
  from = place
  left = null
  return saveAsked(write, how)
}

export function saveAsked(write: Write, how: How) {
  instead = how.instead ?? null
  meets = how.meets ?? null
  return make(write, how)
}

export function saveOfARow(row: Element | null, write: Write, how: How = {}) {
  if (isBusy()) return
  left = leftBy(addressNow(), row)
  void make(write, how)
}

export function saveDraft(drafted: () => { write: Write; draft: Draft } | null) {
  const { turns } = visitsSeen()
  const before = draftsUnderWay ?? Promise.resolve()
  const mine = before
    .then(async () => {
      await underWay
      const saving = drafted()
      if (saving) await makes(saving.write, { box: saving.draft.place, draft: saving.draft }, turns)
    })
    .finally(() => {
      if (draftsUnderWay === mine) draftsUnderWay = null
    })
  draftsUnderWay = mine
}

type Asks<Of extends keyof Boxes> = {
  [One in Of]: Pick<Asked<One>, 'of' | 'given' | 'left'> & { outlasts?: boolean }
}[Of]

function asks<Of extends keyof Boxes>(place: string | null, asked: Asks<Of>) {
  const { shuts } = visitsSeen()
  see({ asked: { outlasts: false, ...asked, place, shuts } as Asked, refused: null })
}

export function ask<Of extends keyof Boxes>(place: string | null, asked: Asks<Of>) {
  from = place
  instead = null
  meets = null
  left = null
  asks(place, asked)
}

export function askOfARow<Of extends keyof Boxes>(row: Element | null, asked: Asks<Of>) {
  left = leftBy(addressNow(), row)
  asks(null, asked)
}

export const inTheMeetingAlone = (path: string) => (isShownAlone() ? `${path}?alone=true` : path)

const theUndo = (token: string, undo: Answers['undo']) => write(inTheMeetingAlone('/api/undo'), token, undo)

export function undo() {
  const { line } = seen
  if (!line?.undo || !isStill(line, visitsSeen())) return
  const { undo, task, leads, draft } = line
  if (draft !== null) {
    if (draft.isUnsaved()) return
    from = draft.place
    left = null
  }
  const goesTo = () => (leads !== null && addressNow() === addressOf(leads.path) ? leads.backTo : null)
  void make((token) => theUndo(token, { undo }), { task: task ?? undefined, leads, goesTo })
}

export function dismiss() {
  isLeft = true
  see({ line: null })
}

export function leave() {
  const { asked } = seen
  isLeft = true
  see({ asked: null, refused: null })
  asked?.left?.()
}

function forget() {
  from = null
  instead = null
  meets = null
  left = null
  isLeft = false
  see({ line: null, asked: null, refused: null, beside: null })
}

export const follower: Follower = { left: tellWhatNoBoxTold, hides: forget, shows: forget }

export const savingSeen = () => seen

const listeners = new Set<() => void>()

export const onSaving = (tell: () => void) => {
  listeners.add(tell)
  changed = () => listeners.forEach((listener) => listener())
  return () => void listeners.delete(tell)
}
