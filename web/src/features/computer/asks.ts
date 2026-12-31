import type { Answers } from '../../generated'
import { asked } from '../../shared/answer'

const SYNC = '/api/computer/sync'

export type Planned = Answers['planned']

export type Synced = Answers['synced']

export const plans = () => asked<Planned>('GET', SYNC)

export const syncs = () => asked<Synced>('POST', SYNC)

export const looks = () => asked<Answers['looked']>('POST', '/api/computer/newest')

export const looksDaily = (on: boolean) =>
  asked<Answers['turned']>('POST', '/api/computer/daily', { on } satisfies Answers['daily'])

export const closes = (version: string) =>
  asked<unknown>('POST', '/api/computer/told', { version } satisfies Answers['closed'])
