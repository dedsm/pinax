import { ClosedScreen } from '../../shared/opening/closed'
import type { Kinds } from '../../shared/opening/offers'
import { LockedBrain, isJustOpened } from './locked'
import { FirstStartScreen, isUnderWay } from './start'

export const kinds = {
  absent: {
    draw: () => <FirstStartScreen />,
    isToldByItself: (lost) => lost === 'unwatched',
    isBare: () => true,
    isUnderWay,
  },
  locked: {
    draw: (closed, _visit, lost) =>
      closed.opens ? <LockedBrain opens={closed.opens} /> : <ClosedScreen why="locked" closed={closed} lost={lost} />,
    isBare: ({ opens }) => opens !== null,
    isUnderWay: isJustOpened,
  },
} satisfies Partial<Kinds>
