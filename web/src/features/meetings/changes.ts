import type { Answers, ClosingShown, MeetingAsked, TopicBox } from '../../generated'
import { write } from '../../network'
import { addressOf } from '../../shared/address'
import { addressNow, openAt, visitsSeen } from '../../shared/opening/opening'
import {
  type Draft,
  type How,
  ask,
  askedNow,
  isAsked,
  isFocused,
  placeOf,
  save,
  saveDraft,
} from '../../shared/saving/saving'
import type { Ticks } from '../../shared/text/cut'
import { areSaved, isHeldBack, isUnsaved, meet as meetTheirs, notesToSave, putDown } from './drafts'

declare module '../../shared/saving/saving' {
  interface Boxes {
    decision: { path: string; title: string }
    closing: { path: string; title: string; closes: ClosingShown }
  }
}

const theMeeting = (token: string, meeting: Answers['meeting']) => write('/api/meeting', token, meeting)

const meet = (place: string, asked: MeetingAsked, how: How) =>
  save(place, (token) => theMeeting(token, asked), { ...how, meets: addressNow() })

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

function notesHeld(path: string) {
  const now = openAt(addressOf(path))
  if (typeof now !== 'object' || now === null || !('page' in now) || !('sheet' in now.page.laid)) return null
  return now.page.laid.sheet.meeting?.notes?.text ?? null
}

const draftOf = (path: string, to: string, title: Draft['title']): Draft => ({
  path,
  place: notesPlace(path),
  title,
  saved: () => areSaved(path, to, isFocused(notesPlace(path))),
  met: (theirs) => meetTheirs(path, theirs, notesHeld(path)),
  isUnsaved: () => isUnsaved(path),
})

const notKept = (isUnsure: boolean) => `Your notes ${isUnsure ? 'may not be' : 'are not'} saved`

export function saveNotes(path: string) {
  saveDraft(() => {
    if (!isUnsaved(path)) return null
    const notes = notesToSave(path, '')
    const asked: MeetingAsked = { path, change: { notes } }
    return { write: (token) => theMeeting(token, asked), draft: draftOf(path, notes.to, notKept) }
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
  const draft = draftOf(path, notes.to, () => 'The meeting is not closed')
  void meet(asked.place, { path, change: { closes: { ...notes, next } } }, { asked, draft })
}
