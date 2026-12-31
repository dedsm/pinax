import type { Answers } from '../../generated'
import { asked } from '../../shared/answer'

const SYNC = '/api/computer/sync'

export type Planned = Answers['planned']

export type Synced = Answers['synced']

export const plans = () => asked<Planned>('GET', SYNC)

export const syncs = () => asked<Synced>('POST', SYNC)
