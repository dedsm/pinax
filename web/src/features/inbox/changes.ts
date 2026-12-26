import type { Answers, Filed, NoteWords, PageNamed, ProjectAsked } from '../../generated'
import { write } from '../../network'
import { INBOX } from '../../shared/address'
import { ask, askOfARow, askedNow, saveAsked, saveOfARow } from '../../shared/saving/saving'

export type Note = NoteWords & { mark: string }

declare module '../../shared/saving/saving' {
  interface Boxes {
    capture: { text: string; about: PageNamed | null }
    project: { note: Note }
  }
}

const theCapture = (token: string, capture: Answers['capture']) => write('/api/capture', token, capture)

const theNote = (token: string, note: Answers['note']) => write('/api/inbox', token, note)

export function askToCapture(text: string, about: PageNamed | null) {
  ask(null, { of: 'capture', given: { text, about }, outlasts: true })
}

export function capture(text: string, about: PageNamed | null) {
  const captured: Answers['capture'] = { text, about: about?.path ?? null }
  const shows = { address: INBOX, name: 'Show the Inbox' }
  void saveAsked((token) => theCapture(token, captured), { shows, asked: askedNow('capture') ?? undefined })
}

export function fileNote(row: Element | null, { path, mark }: Note, filed: Filed) {
  saveOfARow(row, (token) => theNote(token, { path, mark, filed }))
}

export function askToStart(row: Element | null, note: Note) {
  askOfARow(row, { of: 'project', given: { note } })
}

export function start({ path, mark }: Note, project: ProjectAsked) {
  const asked = askedNow('project') ?? undefined
  void saveAsked((token) => theNote(token, { path, mark, filed: { project } }), { asked, backTo: INBOX })
}
