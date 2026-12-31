import { ask, placeOf } from '../../shared/saving/saving'
import type { Connections } from '../start'

declare module '../../shared/saving/saving' {
  interface Boxes {
    sync: { version: string }
    connect: { first: Connections }
  }
}

const MANUAL = 'manual'

const CONNECTED = 'connected'

export const places = {
  manual: placeOf(MANUAL, 'box'),
  sync: placeOf(MANUAL, 'sync'),
  connected: placeOf(CONNECTED, 'box'),
  connect: placeOf(CONNECTED, 'connect'),
}

export const askToSync = (version: string) => ask(places.sync, { of: 'sync', given: { version } })

export const askToConnect = (first: Connections) => ask(places.connect, { of: 'connect', given: { first } })
