import type { Answers, Changeable, MilestoneShown, MilestoneWanted, OpenWork, Wanted } from '../../generated'
import { write } from '../../network'
import { type How, ask, askedNow, leave, save } from '../../shared/saving/saving'

export type Open = Changeable & { open: OpenWork }

declare module '../../shared/saving/saving' {
  interface Boxes {
    date: { change: Open }
    step: { change: Open }
    milestone: { path: string }
    'milestone day': { path: string; milestone: MilestoneShown }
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

const theMilestone = (token: string, milestone: Answers['milestone']) => write('/api/milestone', token, milestone)

function changeMilestone(place: string, path: string, change: MilestoneWanted, how?: How) {
  void save(place, (token) => theMilestone(token, { path, change }), how)
}

export const reach = (place: string, path: string, reached: MilestoneShown) => changeMilestone(place, path, { reached })

export const reopen = (place: string, path: string, reopened: MilestoneShown) =>
  changeMilestone(place, path, { reopened })

export const askForAMilestone = (place: string, path: string) => ask(place, { of: 'milestone', given: { path } })

export const askForItsDay = (place: string, path: string, milestone: MilestoneShown) =>
  ask(place, { of: 'milestone day', given: { path, milestone } })

export function addMilestone(text: string, on: string) {
  const asked = askedNow('milestone')
  if (!asked || asked.place === null) return
  changeMilestone(asked.place, asked.given.path, { added: { text, on } }, { asked })
}

export function dateMilestone(to: string) {
  const asked = askedNow('milestone day')
  if (!asked || asked.place === null) return
  const { path, milestone } = asked.given
  changeMilestone(asked.place, path, { dated: { milestone, to } }, { asked })
}
