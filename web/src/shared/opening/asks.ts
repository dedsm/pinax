import type { Answers, MeetingPart } from '../../generated'
import { ask, inAQuery } from '../../network'

export const exchange = (key: string) => ask<Answers['token']>('POST', '/api/token', key)

export const theScreen = (token: string, asked: string) =>
  ask<Answers['screen'] | Answers['followed']>('GET', asked, token)

export const theScreenSince = (token: string, asked: string, isHidden: boolean, since: Answers['since']) =>
  ask<Answers['followed']>('POST', `${asked}${asked.includes('?') ? '&' : '?'}hidden=${isHidden}`, token, since)

export interface Alone {
  path: string
  shown: MeetingPart[]
}

const KEPT = ['notes', 'between', 'since'] satisfies MeetingPart[]

export const theMeetingAlone = (token: string, { path, shown }: Alone) =>
  ask<Answers['alone']>(
    'GET',
    `/api/alone?path=${inAQuery(encodeURIComponent(path))}${KEPT.map((part) => `&${part}=${shown.includes(part)}`).join('')}`,
    token,
  )

export const thePrivacy = (token: string, page: string) =>
  ask<Answers['privacy']>('GET', `/api/privacy?page=${inAQuery(encodeURIComponent(page))}`, token)

export const theHiding = (token: string, hides: Answers['hides']) =>
  ask<Answers['privacy']>('POST', '/api/privacy', token, hides)

export const theChanges = (token: string) => ask<Answers['changes']>('GET', '/api/changes', token)

export const theChangesSince = (token: string, heard: number) =>
  ask<Answers['changes'] | null>('GET', `/api/changes?since=${heard}`, token)

export const theUnlock = (token: string) => ask<Answers['screen'] | null>('GET', '/api/unlocked', token)
