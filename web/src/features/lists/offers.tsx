import { inAQuery } from '../../network'
import { listAt } from '../../shared/address'
import type { Kinds, Place } from '../../shared/opening/offers'
import { ListScreen } from './list'
import { ListWaits } from './waits'

export const kinds = {
  list: { draw: (words) => <ListScreen {...words} />, tab: ({ title }) => title, isNarrow: () => true },
} satisfies Partial<Kinds>

export const place: Place = {
  asks: (address) => {
    const list = listAt(address)
    return list === null ? null : `/api/list?of=${inAQuery(list)}`
  },
  waits: ListWaits,
  isTold: false,
}
