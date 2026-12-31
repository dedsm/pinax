import type { ComponentType, ReactNode } from 'react'
import type { ListName } from '../../generated'
import type { Lost, Opened, Shown, Visit } from './visit'

type KeyOf<One> = One extends unknown ? keyof One : never

export interface Kind<Words> {
  draw: (words: Words, visit: Visit, lost: Lost | null) => ReactNode
  tab?: (words: Words) => string | null
  entry?: (words: Words) => ListName | null
  isNarrow?: (words: Words) => boolean
  isPlain?: (words: Words) => boolean
  isBare?: (words: Words) => boolean
  isPage?: (words: Words) => boolean
  isCompared?: boolean
  takesNotesAs?: (words: Words) => string | null
  worksOn?: (words: Words) => string | null
  version?: (words: Words) => string | null
  paths?: (words: Words) => string[]
  isToldByItself?: (lost: Lost) => boolean
  isUnderWay?: () => boolean
}

export type Kinds = { [Of in KeyOf<Shown>]: Kind<Extract<Shown, Record<Of, unknown>>[Of]> }

export interface Place {
  asks: (address: string) => string | null
  waits: ComponentType
  isTold: boolean
}

export interface Follower {
  entered?: () => void
  read?: () => void
  emptied?: () => void
  left?: () => void
  hides?: () => void
  shows?: () => void
  saw?: (page: { path: string; version: string }) => void
}

export interface Offered {
  kinds: Kinds
  places: Place[]
  followers: Follower[]
}

let offered: Offered | null = null

export function offer(all: Offered) {
  offered = all
}

export function ofKind<T>(opened: Opened | null, asks: <Words>(kind: Kind<Words>, words: Words) => T): T | null {
  if (!offered || typeof opened !== 'object' || opened === null) return null
  const [is, words] = Object.entries(opened)[0] as [keyof Kinds, unknown]
  return asks(offered.kinds[is] as Kind<unknown>, words)
}

export function placeAt(address: string) {
  for (const place of offered?.places ?? []) {
    const asked = place.asks(address)
    if (asked !== null) return { ...place, asked }
  }
  throw new Error(`No feature opens ${address}`)
}

type Heard = Exclude<keyof Follower, 'saw'>

export const tell = (what: Heard) => offered?.followers.forEach((follower) => follower[what]?.())

export const tellSeen = (page: { path: string; version: string }) =>
  offered?.followers.forEach(({ saw }) => saw?.(page))
