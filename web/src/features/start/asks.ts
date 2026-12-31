import type { Answers } from '../../generated'
import { ask } from '../../network'
import { keptToken } from '../../storage'

export const NO_ANSWER = 'Pinax does not answer. Close it, and start it again.'

async function asked<T>(method: string, path: string, given?: unknown): Promise<T> {
  const said = await ask<{ [Of in keyof T]: T[Of] }>(method, path, keptToken() ?? '', given)
  if (said === 'refused' || said === 'missing') throw new Error(said)
  return said as T
}

export const begins = () => asked<Answers['begins']>('GET', '/api/start')

export const words = async () => (await asked<Answers['words']>('POST', '/api/start/words')).words

export const isEasy = async (password: string) =>
  (await asked<Answers['weighed']>('POST', '/api/start/weigh', { password } satisfies Answers['weigh'])).easy

export const settles = (place: string) =>
  asked<Answers['placed']>('POST', '/api/start/place', { place } satisfies Answers['place'])

export const makes = (given: Answers['make']) => asked<Answers['made']>('POST', '/api/start/make', given)

export const brings = (given: Answers['bring']) => asked<Answers['placed']>('POST', '/api/start/bring', given)

export const whatCame = () => asked<Answers['brought'] | null>('GET', '/api/start/brought')

export const stops = () => asked<Answers['brought']>('POST', '/api/start/stop')

export const opens = (given: Answers['open']) => asked<Answers['opened']>('POST', '/api/start/open', given)

export const connections = () => asked<Answers['connections']>('GET', '/api/start/connections')

export const connects = (given: Answers['connect']) =>
  asked<Answers['connections']>('POST', '/api/start/connect', given)

export const copies = (given: Answers['copy']) => asked<Answers['copied']>('POST', '/api/start/copy', given)
