import type { Answers } from '../../generated'
import { asked } from '../../shared/answer'

const SYNC = '/api/computer/sync'

export type Planned = Answers['planned']

export type Synced = Answers['synced']

export const plans = () => asked<Planned>('GET', SYNC)

export const syncs = () => asked<Synced>('POST', SYNC)

export const looks = () => asked<Answers['looked']>('POST', '/api/computer/newest')

const UPDATE = '/api/computer/update'

export const updates = () => asked<Answers['put'] | null>('POST', UPDATE)

export const isUpdated = () => asked<Answers['put'] | null>('GET', UPDATE)

export const restarts = () => asked<Answers['next']>('POST', '/api/computer/restart')

export const retries = () => asked<Answers['retried']>('POST', '/api/computer/retry')

export const looksDaily = (on: boolean) =>
  asked<Answers['turned']>('POST', '/api/computer/daily', { on } satisfies Answers['daily'])

export const closes = (version: string) =>
  asked<unknown>('POST', '/api/computer/told', { version } satisfies Answers['closed'])
