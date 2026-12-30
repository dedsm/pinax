import type { Answers } from '../../generated'
import { ask, line } from '../../network'

export type { Line } from '../../network'

export interface Size {
  cols: number
  rows: number
}

export const theTitles = (token: string, asked: Answers['pages']) =>
  ask<Answers['titles']>('POST', '/api/titles', token, asked)

export const startSession = (token: string, page: string, { cols, rows }: Size) =>
  ask<Answers['started']>('POST', `/api/session?from=${encodeURIComponent(page)}&cols=${cols}&rows=${rows}`, token)

export const endSession = (token: string, address: string) =>
  ask<Answers['settled']>('POST', `/api/session/end?at=${encodeURIComponent(address)}`, token)

export const moveSession = (token: string, address: string, page: string) => {
  const [at, to] = [address, page].map(encodeURIComponent)
  return ask<Answers['settled']>('POST', `/api/session/page?at=${at}&to=${to}`, token)
}

export const prepareSession = (token: string, address: string, page: string) => {
  const [at, meeting] = [address, page].map(encodeURIComponent)
  return ask<Answers['settled']>('POST', `/api/session/prepare?at=${at}&for=${meeting}`, token)
}

export const theSessions = (token: string, heard: (said: Answers['listed']) => void, ended: () => void) =>
  line(token, '/api/sessions', (said) => heard(JSON.parse(String(said))), ended)

export const theTerminal = (
  token: string,
  address: string,
  { cols, rows }: Size,
  heard: (said: string | ArrayBuffer) => void,
  ended: () => void,
) => line(token, `/api/session?at=${encodeURIComponent(address)}&cols=${cols}&rows=${rows}`, heard, ended)
