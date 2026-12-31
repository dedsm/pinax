import type { Answers } from '../../generated'

export type Begins = Answers['begins']

export type Kept = Extract<Answers['copied'], { whole: unknown }>['whole']

export type Connections = Answers['connections']

type Stand = 'offered' | 'connected' | 'failed'

export const namesOf = ({ agents }: Connections, stand: Stand) =>
  agents.filter(({ stands }) => (typeof stands === 'object' ? 'failed' : stands) === stand).map(({ name }) => name)

export const isOffered = (now: Connections) => now.reminders === 'offered' || namesOf(now, 'offered').length > 0

export type Way = { is: 'password' } | { is: 'gpg'; id: string; whose: string } | { is: 'file' }

export interface Typing {
  isOwn: boolean
  words: string
  first: string
  again: string
}

export const NOTHING_TYPED: Typing = { isOwn: false, words: '', first: '', again: '' }

export interface Doing {
  isBusy: boolean
  failed: string | null
}

export type During = (does: () => Promise<void>) => Promise<void>
