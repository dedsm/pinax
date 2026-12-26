import type { NotesAsked } from '../../generated'
import { onClosing } from '../../shared/window'

export interface Draft {
  was: string
  typed: string
  met: string | null
  shown: string | null
}

let drafts: ReadonlyMap<string, Draft> = new Map()
const listeners = new Set<() => void>()

function hold(path: string, draft: Draft | null) {
  const others = [...drafts].filter(([other]) => other !== path)
  drafts = new Map(draft ? [...others, [path, draft]] : others)
  listeners.forEach((tell) => tell())
}

const isOwed = (draft: Draft | undefined): draft is Draft => draft !== undefined && draft.typed !== draft.was

export const isUnsaved = (path: string) => isOwed(drafts.get(path))

export const isHeldBack = (path: string) => {
  const draft = drafts.get(path)
  return isOwed(draft) && draft.met === draft.typed
}

export function type(path: string, held: string, typed: string) {
  const draft = drafts.get(path)
  hold(path, { was: draft?.was ?? held, met: draft?.met ?? null, shown: draft?.shown ?? null, typed })
}

export function putDown(path: string) {
  if (drafts.has(path) && !isUnsaved(path)) hold(path, null)
}

export function notesToSave(path: string, held: string): NotesAsked {
  const { was, typed } = drafts.get(path) ?? { was: held, typed: held }
  return { was, to: typed }
}

export function areSaved(path: string, to: string, isBeingWritten: boolean) {
  const draft = drafts.get(path)
  if (!draft) return
  const isDone = draft.typed === to && !isBeingWritten
  hold(path, isDone ? null : { ...draft, was: to, met: null })
}

export function meet(path: string, now: string, shown: string | null) {
  const draft = drafts.get(path)
  hold(path, isOwed(draft) ? { ...draft, was: now, met: draft.typed, shown } : null)
}

export const areMet = (path: string) => (drafts.get(path)?.met ?? null) !== null

export function forgetNotes() {
  drafts = new Map()
  listeners.forEach((tell) => tell())
}

export const notesSeen = () => drafts

export const onNotes = (tell: () => void) => {
  listeners.add(tell)
  return () => void listeners.delete(tell)
}

onClosing(() => [...drafts.values()].some(isOwed))
