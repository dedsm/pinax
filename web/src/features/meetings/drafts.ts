import type { NotesAsked } from '../../generated'
import { onClosing } from '../../shared/window'

export interface Draft {
  was: string
  typed: string
  met: string | null
  shown: string | null
}

export interface Drafts {
  of: ReadonlyMap<string, Draft>
}

let drafts: Drafts = { of: new Map() }
let aside: Drafts = { of: new Map() }
const listeners = new Set<() => void>()

const told = () => listeners.forEach((tell) => tell())

function hold(on: Drafts, path: string, draft: Draft | null) {
  const others = [...on.of].filter(([other]) => other !== path)
  on.of = new Map(draft ? [...others, [path, draft]] : others)
  told()
}

export const draftsNow = () => drafts

const isOwed = (draft: Draft | undefined): draft is Draft => draft !== undefined && draft.typed !== draft.was

export const isUnsaved = (path: string, on = drafts) => isOwed(on.of.get(path))

export const isHeldBack = (path: string) => {
  const draft = drafts.of.get(path)
  return isOwed(draft) && draft.met === draft.typed
}

export function type(path: string, held: string, typed: string) {
  const draft = drafts.of.get(path)
  hold(drafts, path, { was: draft?.was ?? held, met: draft?.met ?? null, shown: draft?.shown ?? null, typed })
}

export function putDown(path: string) {
  if (drafts.of.has(path) && !isUnsaved(path)) hold(drafts, path, null)
}

export function notesToSave(path: string, held: string, on = drafts): NotesAsked {
  const { was, typed } = on.of.get(path) ?? { was: held, typed: held }
  return { was, to: typed }
}

export function areSaved(on: Drafts, path: string, to: string, isBeingWritten: boolean) {
  const draft = on.of.get(path)
  if (!draft) return
  const isDone = draft.typed === to && !isBeingWritten
  hold(on, path, isDone ? null : { ...draft, was: to, met: null })
}

export function meet(on: Drafts, path: string, now: string, shown: string | null) {
  const draft = on.of.get(path)
  hold(on, path, isOwed(draft) ? { ...draft, was: now, met: draft.typed, shown } : null)
}

export const areMet = (path: string) => (drafts.of.get(path)?.met ?? null) !== null

export function forgetNotes() {
  drafts = { of: new Map() }
  aside = { of: new Map() }
  told()
}

function gather() {
  for (const [path, draft] of drafts.of) {
    const before = aside.of.get(path)
    if (isOwed(draft)) hold(aside, path, before ? { ...before, typed: `${before.typed}\n\n${draft.typed}` } : draft)
  }
}

export function putAside() {
  if (aside.of.size === 0) aside = drafts
  else gather()
  drafts = { of: new Map() }
  told()
}

export function takeBack() {
  gather()
  drafts = aside
  aside = { of: new Map() }
  told()
}

export const notesSeen = () => drafts.of

export const onNotes = (tell: () => void) => {
  listeners.add(tell)
  return () => void listeners.delete(tell)
}

onClosing(() => [drafts, aside].some((on) => [...on.of.values()].some(isOwed)))
