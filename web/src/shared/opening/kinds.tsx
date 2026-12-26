import { ClosedScreen } from './closed'
import type { Kinds } from './offers'
import { ShutScreen } from './shut'

export const closedKinds = {
  locked: { draw: (closed, _visit, lost) => <ClosedScreen why="locked" closed={closed} lost={lost} /> },
  unlocking: {
    draw: (closed, _visit, lost) => <ClosedScreen why="locked" closed={closed} lost={lost} />,
    isToldByItself: (lost) => lost === 'unwatched',
  },
  absent: {
    draw: (closed, _visit, lost) => <ClosedScreen why="absent" closed={closed} lost={lost} />,
    isToldByItself: (lost) => lost === 'unwatched',
  },
  unreadable: { draw: (closed, _visit, lost) => <ClosedScreen why="unreadable" closed={closed} lost={lost} /> },
  shut: { draw: (why) => <ShutScreen why={why} />, isToldByItself: () => true },
} satisfies Partial<Kinds>
