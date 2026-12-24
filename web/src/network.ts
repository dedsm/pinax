import type { Answers } from './generated'

type Asked<T> = T | 'refused' | 'missing'

async function ask<T>(method: string, path: string, secret: string): Promise<Asked<T>> {
  const answer = await fetch(path, { method, headers: { authorization: `Bearer ${secret}` } })
  const said = await answer.text()
  if (answer.status === 403) return 'refused'
  if (answer.status === 404) return 'missing'
  if (!answer.ok) throw new Error(`${path}: ${answer.status}`)
  return JSON.parse(said) as T
}

export const exchange = (key: string) => ask<Answers['token']>('POST', '/api/token', key)

export const theDay = (token: string) => ask<Answers['screen']>('GET', '/api/day', token)

export const thePage = (token: string, encoded: string) =>
  ask<Answers['screen']>('GET', `/api/page?path=${encoded}`, token)
