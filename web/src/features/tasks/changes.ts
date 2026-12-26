import type { Answers, DateOfTask, TaskAsked } from '../../generated'
import { write } from '../../network'
import { type How, ask, askedNow, leave, placeOf, save, saveOfARow } from '../../shared/saving/saving'

export interface TaskHere {
  id: string
  title: string
  path: string
}

declare module '../../shared/saving/saving' {
  interface Boxes {
    'task date': { task: TaskHere; change: DateOfTask }
    under: { task: TaskHere }
    'new task': object
  }
}

const theTask = (token: string, task: Answers['task']) => write('/api/task', token, task)

export const underPlace = (path: string) => placeOf(path, 'under')

export const datePlace = (path: string) => placeOf(path, 'date')

export function finishTask(row: Element | null, id: string, text: string) {
  saveOfARow(row, (token) => theTask(token, { done: id }), { task: text })
}

function changeTask(place: string, { title }: Pick<TaskHere, 'title'>, asked: TaskAsked, how: How = {}) {
  void save(place, (token) => theTask(token, asked), { ...how, task: title })
}

export const finishHere = (place: string, task: TaskHere) => changeTask(place, task, { done: task.id })

export const openAgain = (place: string, task: TaskHere) => changeTask(place, task, { reopened: task.id })

export const askForItsDate = (place: string, task: TaskHere, change: DateOfTask) =>
  ask(place, { of: 'task date', given: { task, change } })

export const askWhatItIsUnder = (place: string, task: TaskHere) => ask(place, { of: 'under', given: { task } })

export const askForATask = (place: string) => ask(place, { of: 'new task', given: {} })

export function dateTask(to: string | null) {
  const asked = askedNow('task date')
  leave()
  if (!asked || asked.place === null) return
  const { task, change } = asked.given
  changeTask(asked.place, task, { due: { task: task.id, was: change.due, to } })
}

export function putUnder(page: string) {
  const asked = askedNow('under')
  if (!asked || asked.place === null) return
  const { task } = asked.given
  changeTask(asked.place, task, { under: { task: task.id, page } }, { asked, instead: datePlace(task.path) })
}

export function addTask(text: string, under: string | null, due: string | null) {
  const asked = askedNow('new task')
  if (!asked || asked.place === null) return
  changeTask(asked.place, { title: text }, { added: { text, under, due } }, { asked, opens: true })
}
