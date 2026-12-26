import type { Among, Answers, FoundWords } from '../../generated'
import { ask } from '../../network'
import type { Shut } from '../../shared/opening/visit'
import { keptToken } from '../../storage'

const theFound = (token: string, sought: Answers['sought'], signal: AbortSignal) =>
  ask<Answers['found']>('POST', '/api/find', token, sought, signal)

export type Found = FoundWords | { shut: Shut }

export async function foundFor(words: string, among: Among, signal: AbortSignal): Promise<Found> {
  const token = keptToken()
  if (!token) return { shut: 'no key' }
  try {
    const found = await theFound(token, { words, among }, signal)
    return typeof found === 'string' ? { shut: 'ended' } : found
  } catch {
    return { shut: 'silent' }
  }
}
