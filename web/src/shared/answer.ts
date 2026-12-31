import { ask } from '../network'
import { keptToken } from '../storage'

export const NO_ANSWER = 'Pinax does not answer. Close it, and start it again.'

export async function asked<T>(method: string, path: string, given?: unknown): Promise<T> {
  const said = await ask<{ [Of in keyof T]: T[Of] }>(method, path, keptToken() ?? '', given)
  if (said === 'refused' || said === 'missing') throw new Error(said)
  return said as T
}
