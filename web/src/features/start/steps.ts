import type { Answers } from '../../generated'

export type Begins = Answers['begins']

export type Kept = Extract<Answers['copied'], { whole: unknown }>['whole']

export type Connections = Answers['connections']

export type Stand = 'offered' | 'connected' | 'configured' | 'left' | 'failed'

export const standOf = (stands: Connections['reminders']): Stand => (typeof stands === 'object' ? 'failed' : stands)

export const namesOf = ({ agents }: Connections, ...stand: Stand[]) =>
  agents.filter(({ stands }) => stand.includes(standOf(stands))).map(({ name }) => name)

const hasReminders = ({ reminders }: Connections) => ['connected', 'configured'].includes(standOf(reminders))

export function connectedIn(now: Connections) {
  const agents = namesOf(now, 'connected', 'configured')
  if (agents.length === 0) return hasReminders(now) ? 'Reminders' : null
  return `${agents.join(' and ')}${hasReminders(now) ? ', and reminders' : ''}`
}

export const isOffered = (now: Connections) => now.reminders === 'offered' || namesOf(now, 'offered').length > 0

export interface OpenedBy {
  isPassword: boolean
  gpg: string | null
  isFile: boolean
}

export const NOTHING_CHOSEN: OpenedBy = { isPassword: false, gpg: null, isFile: false }

export type ReadyStore = Extract<Answers['made'], { made: unknown }>['made']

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
