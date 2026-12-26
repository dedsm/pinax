import type { Follower, Kinds } from '../../shared/opening/offers'
import { ChangedScreen } from './changed'
import { sees } from './seeing'

export const kinds = {
  changed: { draw: (words) => <ChangedScreen {...words} />, tab: ({ title }) => title, isNarrow: () => true },
} satisfies Partial<Kinds>

export const follower: Follower = { saw: (page) => void sees([page], false) }
