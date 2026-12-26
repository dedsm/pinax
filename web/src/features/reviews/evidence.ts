import type { Answers, Lines } from '../../generated'
import { ask, inAQuery } from '../../network'
import { keptToken } from '../../storage'

const theEvidence = (token: string, encoded: string) =>
  ask<Answers['evidence']>('GET', `/api/evidence?of=${inAQuery(encoded)}`, token)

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
