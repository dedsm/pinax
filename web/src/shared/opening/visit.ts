import type { Answers } from '../../generated'
import type { Kept, Line } from './place'

export type Shut = 'used' | 'no key' | 'ended' | 'silent'

export type Lost = 'ended' | 'unwatched'

export type Shown = Answers['screen'] | { shut: Shut }

export type Opened = Shown | 'missing'

export type Pages = Answers['changes']['pages']

export type Told = Omit<Answers['followed'], 'now'> & { now: Opened }

export interface Visit {
  id: number
  address: string
  opened: Promise<Told>
  now: Opened | null
  asOf: string
  marked: Answers['followed']['marked']
  was: Opened | null
  uncompared: string | null
  hidden: string | null
  stale: boolean
  kept: Kept | null
  told: Pages | null
  lines: Line[]
  top: number
  focused: HTMLElement | null
}
