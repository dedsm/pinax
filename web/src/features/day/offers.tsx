import { DAY } from '../../shared/address'
import type { Kinds, Place } from '../../shared/opening/offers'
import { DayScreen } from './day'
import { DayWaits } from './waits'

export const kinds = {
  day: {
    draw: (words, { marked }) => <DayScreen words={words} marked={marked && 'day' in marked ? marked.day : []} />,
    isNarrow: () => true,
    isCompared: true,
    paths: ({ groups, lists }) => [...groups, ...lists].flatMap(({ rows }) => rows.flatMap(({ path }) => path ?? [])),
  },
} satisfies Partial<Kinds>

export const place: Place = {
  asks: (address) => (address === DAY ? '/api/day' : null),
  waits: DayWaits,
  isTold: true,
}
