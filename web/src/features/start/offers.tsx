import type { Kinds } from '../../shared/opening/offers'
import { FirstStartScreen, isUnderWay } from './start'

export const kinds = {
  absent: {
    draw: () => <FirstStartScreen />,
    isToldByItself: (lost) => lost === 'unwatched',
    isUnderWay,
  },
} satisfies Partial<Kinds>
