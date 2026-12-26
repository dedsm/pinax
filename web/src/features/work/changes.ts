import type { Answers, Changeable, OpenWork, Wanted } from '../../generated'
import { write } from '../../network'
import { ask, askedNow, leave, save } from '../../shared/saving/saving'

export type Open = Changeable & { open: OpenWork }

declare module '../../shared/saving/saving' {
  interface Boxes {
    date: { change: Open }
    step: { change: Open }
  }
}

export const isOpen = (change: Changeable | null): change is Open => change !== null && change.open !== null

const theChange = (token: string, change: Answers['change']) => write('/api/change', token, change)

export function change(place: string, path: string, wanted: Wanted) {
  void save(place, (token) => theChange(token, { path, change: wanted }))
}

export const askFor = (of: 'date' | 'step', place: string, change: Open) => ask(place, { of, given: { change } })

function answer(wanted: (open: OpenWork) => Wanted) {
  const asked = askedNow('date') ?? askedNow('step')
  leave()
  if (!asked || asked.place === null) return
  const { path, open } = asked.given.change
  change(asked.place, path, wanted(open))
}

export const moveTo = (due: string | null) => answer((open) => ({ due: { was: open.due, to: due } }))

export const stepTo = (next: string | null) => answer(({ step }) => ({ step: { was: step, to: next } }))

export const finish = () => answer(({ standing, step }) => ({ finish: { was: standing, step } }))
