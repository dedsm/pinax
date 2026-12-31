import { COMPUTER } from '../../shared/address'
import type { Kinds, Place } from '../../shared/opening/offers'
import { readAgainAt } from '../../shared/opening/opening'
import type { Drawn } from '../../shared/saving/box'
import { leave } from '../../shared/saving/saving'
import { ConnectDialog } from '../start'
import { ComputerScreen, TITLE } from './computer'
import { SyncDialog } from './sync'
import { ComputerWaits } from './waits'

export const kinds = {
  computer: { draw: (words) => <ComputerScreen {...words} />, tab: () => TITLE, isNarrow: () => true },
} satisfies Partial<Kinds>

export const place: Place = {
  asks: (address) => (address === COMPUTER ? '/api/computer' : null),
  waits: ComputerWaits,
  isTold: false,
}

function close() {
  leave()
  void readAgainAt(COMPUTER)
}

export const boxes = {
  sync: ({ version }) => <SyncDialog version={version} close={close} />,
  connect: ({ first }) => <ConnectDialog first={first} close={close} />,
} satisfies Partial<Drawn>
