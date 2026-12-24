import type { Answers } from './generated'

type Asked<T> = T | 'refused' | 'missing'

const NOTHING_YET = 204

async function ask<T>(method: string, path: string, secret: string, given?: unknown): Promise<Asked<T>> {
  const body = given === undefined ? undefined : JSON.stringify(given)
  const answer = await fetch(path, { method, body, headers: { authorization: `Bearer ${secret}` } })
  const said = await answer.text()
  if (answer.status === 403) return 'refused'
  if (answer.status === 404) return 'missing'
  if (!answer.ok) throw new Error(`${path}: ${answer.status}`)
  return (answer.status === NOTHING_YET ? null : JSON.parse(said)) as T
}

const asked = (address: string) => (address === '/' ? '/api/day' : `/api/page?path=${address.slice(1)}`)

export const exchange = (key: string) => ask<Answers['token']>('POST', '/api/token', key)

export const theScreen = (token: string, address: string) => ask<Answers['screen']>('GET', asked(address), token)

export const theScreenSince = (token: string, address: string, was: Answers['screen']) =>
  ask<Answers['followed']>('POST', asked(address), token, was)

export const theChanges = (token: string) => ask<Answers['changes']>('GET', '/api/changes', token)

export const theChangesSince = (token: string, heard: number) =>
  ask<Answers['changes'] | null>('GET', `/api/changes?since=${heard}`, token)
