import { createContext, useState } from 'react'
import type { Mark } from '../generated'
import { Button } from '../ui'

export const Within = createContext<{ first: number; named?: string }>({ first: Infinity })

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

export const More = ({ hidden, showAll }: Pick<Cut<unknown>, 'hidden' | 'showAll'>) =>
  hidden > 0 && <Button variant="invisible" onClick={showAll}>{`Show ${hidden} more`}</Button>
