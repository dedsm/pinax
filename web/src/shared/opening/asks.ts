import type { Answers } from '../../generated'
import { ask } from '../../network'

export const exchange = (key: string) => ask<Answers['token']>('POST', '/api/token', key)

export const theScreen = (token: string, asked: string) =>
  ask<Answers['screen'] | Answers['followed']>('GET', asked, token)

export const theScreenSince = (token: string, asked: string, since: Answers['since']) =>
  ask<Answers['followed']>('POST', asked, token, since)

export const theChanges = (token: string) => ask<Answers['changes']>('GET', '/api/changes', token)

export const theChangesSince = (token: string, heard: number) =>
  ask<Answers['changes'] | null>('GET', `/api/changes?since=${heard}`, token)

export const theUnlock = (token: string) => ask<Answers['screen'] | null>('GET', '/api/unlocked', token)
