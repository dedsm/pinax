import type { Answers, Filed, NoteWords, PageNamed, ProjectAsked } from '../../generated'
import { write } from '../../network'
import { INBOX } from '../../shared/address'
import type { Follower } from '../../shared/opening/offers'
import { visitsSeen } from '../../shared/opening/opening'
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

interface Typed {
  text: string
  about: PageNamed | null
}

let typed: Typed | null = null
let aside: Typed | null = null

export const type = (now: Typed | null) => {
  typed = now
}

export function askToCapture(text: string, about: PageNamed | null) {
  type({ text, about })
  ask(null, { of: 'capture', given: { text, about }, outlasts: true, left: () => type(null) })
}

export function capture(text: string, about: PageNamed | null) {
  const captured: Answers['capture'] = { text, about: about?.path ?? null }
  const shows = visitsSeen().isHidden ? undefined : { address: INBOX, name: 'Show the Inbox' }
  const asked = askedNow('capture') ?? undefined
  void saveAsked((token) => theCapture(token, captured), { shows, asked }).then((isKept) => {
    if (!isKept) return
    if (typed?.text === text) typed = null
    if (aside?.text === text) aside = null
  })
}

function putAside() {
  if (typed?.text.trim()) aside = { text: [aside?.text, typed.text].filter(Boolean).join('\n\n'), about: typed.about }
  typed = null
}

function takeBack() {
  putAside()
  const back = aside
  aside = null
  if (back) askToCapture(back.text, back.about)
}

export const follower: Follower = { hides: putAside, shows: takeBack }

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
