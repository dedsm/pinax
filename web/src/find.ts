import type { Among, FoundWords } from './generated'
import { theFound } from './network'
import type { Shut } from './opening'
import { keptToken } from './storage'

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
