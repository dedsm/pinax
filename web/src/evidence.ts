import type { Lines } from './generated'
import { theEvidence } from './network'
import { keptToken } from './storage'

export async function evidenceOf(person: string): Promise<Lines | null> {
  const token = keptToken()
  if (!token) return null
  try {
    const found = await theEvidence(token, encodeURIComponent(person))
    return typeof found === 'string' ? null : found
  } catch {
    return null
  }
}
