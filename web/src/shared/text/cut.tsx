import { type ReactNode, createContext, useState } from 'react'
import type { Mark, MilestoneShown } from '../../generated'
import { Button } from '../../ui'

export interface Ticks {
  placeOf: (topic: string) => string
  tick: (topic: string, to: boolean) => void
}

export interface Milestones {
  day: (of: MilestoneShown, said: string | undefined) => ReactNode
  settle: (of: MilestoneShown) => ReactNode
}

interface Around {
  first: number
  named?: string
  ticks?: Ticks
  milestones?: Milestones
}

export const Within = createContext<Around>({ first: Infinity })

interface Cut<T> {
  shown: T[]
  hidden: number
  showAll: () => void
}

export function useCut<T>(of: T[], first: number, isMarked: (one: T) => boolean): Cut<T> {
  const [all, setAll] = useState(false)
  const hidden = all ? [] : of.slice(first)
  if (hidden.some(isMarked)) setAll(true)
  return { shown: all ? of : of.slice(0, first), hidden: hidden.length, showAll: () => setAll(true) }
}

export const isMarkedItself = ({ mark }: { mark: Mark | null }) => mark !== null

interface MoreProps extends Pick<Cut<unknown>, 'hidden' | 'showAll'> {
  size?: 'small' | 'medium'
}

export const More = ({ hidden, showAll, size = 'medium' }: MoreProps) =>
  hidden > 0 && <Button variant="invisible" size={size} onClick={showAll}>{`Show ${hidden} more`}</Button>
