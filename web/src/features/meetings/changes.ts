import type { Answers, ClosingShown, MeetingAsked, TopicBox } from '../../generated'
import { write } from '../../network'
import { addressOf } from '../../shared/address'
import { addressNow, openAt, visitsSeen } from '../../shared/opening/opening'
import {
  type Draft,
  type How,
  ask,
  askedNow,
  inTheMeetingAlone,
  isAsked,
  isFocused,
  placeOf,
  save,
  saveDraft,
} from '../../shared/saving/saving'
import type { Ticks } from '../../shared/text/cut'
import {
  type Drafts,
  areSaved,
  draftsNow,
  isHeldBack,
  isUnsaved,
  meet as meetTheirs,
  notesToSave,
  putDown,
} from './drafts'

declare module '../../shared/saving/saving' {
  interface Boxes {
    decision: { path: string; title: string }
    closing: { path: string; title: string; closes: ClosingShown }
  }
}

function theMeeting(meeting: Answers['meeting']) {
  const at = inTheMeetingAlone('/api/meeting')
  return (token: string) => write(at, token, meeting)
}

const meet = (place: string, asked: MeetingAsked, how: How) =>
  save(place, theMeeting(asked), { ...how, meets: addressNow() })

export const addTopic = (place: string, { path, on }: TopicBox, topic: string) =>
  meet(place, { path, change: { adds: { topic, on } } }, { box: place })

export function ticksOf(path: string): Ticks {
  const tickPlace = (topic: string) => placeOf(path, `tick:${encodeURIComponent(topic)}`)
  return {
    placeOf: tickPlace,
    tick: (topic, to) => void meet(tickPlace(topic), { path, change: { ticks: { topic, to } } }, {}),
  }
}

export function askToDecide(place: string, path: string, title: string) {
  ask(place, { of: 'decision', given: { path, title } })
}

export function decide(what: string, why: string) {
  const asked = askedNow('decision')
  if (!asked || asked.place === null) return
  void meet(asked.place, { path: asked.given.path, change: { decides: { what, why } } }, { asked })
}

export const notesPlace = (path: string) => placeOf(path, 'notes')

function pageAt(path: string) {
  const now = openAt(addressOf(path))
  return typeof now === 'object' && now !== null && 'page' in now ? now.page : null
}

function sheetAt(path: string) {
  const laid = pageAt(path)?.laid
  return laid && 'sheet' in laid ? laid.sheet : null
}

const notesHeld = (path: string) => sheetAt(path)?.meeting?.notes?.text ?? null

function isBoxToCome(path: string) {
  if (openAt(addressOf(path)) === null) return true
  const sheet = sheetAt(path)
  const isEmpty = sheet?.body.length === 0 && !pageAt(path)?.takes_notes
  return isEmpty || (sheet?.meeting ?? null) !== null
}

const draftOf = (on: Drafts, path: string, to: string, title: Draft['title']): Draft => ({
  path,
  place: notesPlace(path),
  title,
  saved: () => areSaved(on, path, to, isFocused(notesPlace(path))),
  met: (theirs) => meetTheirs(on, path, theirs, notesHeld(path)),
  isUnsaved: () => isUnsaved(path, on),
  isBoxToCome: () => isBoxToCome(path),
})

const notKept = (isUnsure: boolean) => `Your notes ${isUnsure ? 'may not be' : 'are not'} saved`

export function saveNotes(path: string) {
  const on = draftsNow()
  const at = inTheMeetingAlone('/api/meeting')
  saveDraft(() => {
    if (!isUnsaved(path, on)) return null
    const notes = notesToSave(path, '', on)
    const asked: MeetingAsked = { path, change: { notes } }
    return { write: (token) => write(at, token, asked), draft: draftOf(on, path, notes.to, notKept) }
  })
}

export function leaveNotes(path: string) {
  if (isAsked(askedNow('closing'), visitsSeen().shuts) || isHeldBack(path)) return
  if (isUnsaved(path)) saveNotes(path)
  else putDown(path)
}

export function askToClose(place: string, path: string, title: string, closes: ClosingShown) {
  ask(place, { of: 'closing', given: { path, title, closes }, left: () => leaveNotes(path) })
}

export function close(next: string | null) {
  const asked = askedNow('closing')
  if (!asked || asked.place === null) return
  const { path } = asked.given
  const notes = notesToSave(path, notesHeld(path) ?? '')
  const draft = draftOf(draftsNow(), path, notes.to, () => 'The meeting is not closed')
  void meet(asked.place, { path, change: { closes: { ...notes, next } } }, { asked, draft })
}
