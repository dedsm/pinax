import type { DateOfTask } from '../../generated'
import { inAQuery } from '../../network'
import { under } from '../../shared/address'
import type { Kinds, Place } from '../../shared/opening/offers'
import { SheetWaits } from '../../shared/sheet/waits'
import { DateDialog } from '../work'
import { type TaskHere, dateTask } from './changes'
import { TaskScreen } from './task'
import { NewTaskDialog, UnderDialog } from './tasking'
import { TasksScreen } from './tasks'

export const kinds = {
  tasks: { draw: (words) => <TasksScreen {...words} />, tab: ({ title }) => title, isNarrow: () => true },
  task: {
    draw: (words, { address }) => <TaskScreen {...words} address={address} />,
    tab: ({ title }) => title,
    entry: () => 'tasks',
    worksOn: ({ settles, title }) => settles && title,
  },
} satisfies Partial<Kinds>

export const place: Place = {
  asks: (address) => {
    const task = under('/tasks/', address)
    return task === null ? null : `/api/task?id=${inAQuery(task)}`
  },
  waits: SheetWaits,
  isTold: false,
}

export const boxes = {
  'task date': ({ task, change }: { task: TaskHere; change: DateOfTask }) => (
    <DateDialog {...change} title={task.title} save={dateTask} />
  ),
  under: UnderDialog,
  'new task': NewTaskDialog,
}
