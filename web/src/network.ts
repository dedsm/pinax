import { listAt, taskAt } from './address'
import type { Answers } from './generated'

type Asked<T> = T | 'refused' | 'missing'

const NOTHING_YET = 204

export interface Line {
  say: (said: string | Uint8Array<ArrayBuffer>) => void
  end: () => void
}

function line(token: string, path: string, heard: (said: string | ArrayBuffer) => void, ended: () => void): Line {
  const socket = new WebSocket(`ws://${location.host}${path}`, ['pinax', token])
  const waiting: (string | Uint8Array<ArrayBuffer>)[] = []
  socket.binaryType = 'arraybuffer'
  socket.addEventListener('open', () => waiting.splice(0).forEach((said) => socket.send(said)))
  socket.addEventListener('message', ({ data }) => heard(data))
  socket.addEventListener('close', ended)
  return {
    say: (said) => {
      if (socket.readyState === WebSocket.CONNECTING) waiting.push(said)
      else if (socket.readyState === WebSocket.OPEN) socket.send(said)
    },
    end: () => {
      socket.removeEventListener('close', ended)
      socket.close()
    },
  }
}

async function send(method: string, path: string, secret: string, given?: unknown, signal?: AbortSignal) {
  const body = given === undefined ? undefined : JSON.stringify(given)
  const answer = await fetch(path, { method, body, signal, headers: { authorization: `Bearer ${secret}` } })
  const said = await answer.text()
  if (!answer.ok && answer.status !== 403 && answer.status !== 404) throw new Error(`${path}: ${answer.status}`)
  return { status: answer.status, said }
}

async function ask<T>(...asked: Parameters<typeof send>): Promise<Asked<T>> {
  const { status, said } = await send(...asked)
  if (status === 403) return 'refused'
  if (status === 404) return 'missing'
  return (status === NOTHING_YET ? null : JSON.parse(said)) as T
}

async function write(path: string, token: string, given: unknown): Promise<Answers['answered'] | 'refused'> {
  const { status, said } = await send('POST', path, token, given)
  return status === 403 ? 'refused' : (JSON.parse(said) as Answers['answered'])
}

const inAQuery = (encoded: string) => encoded.replace(/[&+]/g, encodeURIComponent)

function asked(address: string) {
  if (address === '/') return '/api/day'
  const list = listAt(address)
  if (list !== null) return `/api/list?of=${inAQuery(list)}`
  const task = taskAt(address)
  if (task !== null) return `/api/task?id=${inAQuery(task)}`
  return `/api/page?path=${inAQuery(address.slice(1))}`
}

export const theSide = (token: string) => ask<Answers['side']>('GET', '/api/side', token)

export const exchange = (key: string) => ask<Answers['token']>('POST', '/api/token', key)

export const theScreen = (token: string, address: string) =>
  ask<Answers['screen'] | Answers['followed']>('GET', asked(address), token)

export const theScreenSince = (token: string, address: string, since: Answers['since']) =>
  ask<Answers['followed']>('POST', asked(address), token, since)

export const theSeen = (token: string, seen: Answers['seen']) => ask<Answers['kept']>('POST', '/api/seen', token, seen)

export const theChange = (token: string, change: Answers['change']) => write('/api/change', token, change)

export const theTask = (token: string, task: Answers['task']) => write('/api/task', token, task)

export const theMeeting = (token: string, meeting: Answers['meeting']) => write('/api/meeting', token, meeting)

export const theCapture = (token: string, capture: Answers['capture']) => write('/api/capture', token, capture)

export const theNote = (token: string, note: Answers['note']) => write('/api/inbox', token, note)

export const theUndo = (token: string, undo: Answers['undo']) => write('/api/undo', token, undo)

export const theFound = (token: string, sought: Answers['sought'], signal: AbortSignal) =>
  ask<Answers['found']>('POST', '/api/find', token, sought, signal)

export const theTitles = (token: string, asked: Answers['pages']) =>
  ask<Answers['titles']>('POST', '/api/titles', token, asked)

export const theEvidence = (token: string, encoded: string) =>
  ask<Answers['evidence']>('GET', `/api/evidence?of=${inAQuery(encoded)}`, token)

export const theChanges = (token: string) => ask<Answers['changes']>('GET', '/api/changes', token)

export const theChangesSince = (token: string, heard: number) =>
  ask<Answers['changes'] | null>('GET', `/api/changes?since=${heard}`, token)

export const theUnlock = (token: string) => ask<Answers['screen'] | null>('GET', '/api/unlocked', token)

export interface Size {
  cols: number
  rows: number
}

export const startSession = (token: string, page: string, { cols, rows }: Size) =>
  ask<Answers['started']>('POST', `/api/session?from=${encodeURIComponent(page)}&cols=${cols}&rows=${rows}`, token)

export const endSession = (token: string, address: string) =>
  ask<Answers['settled']>('POST', `/api/session/end?at=${encodeURIComponent(address)}`, token)

export const moveSession = (token: string, address: string, page: string) => {
  const [at, to] = [address, page].map(encodeURIComponent)
  return ask<Answers['settled']>('POST', `/api/session/page?at=${at}&to=${to}`, token)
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
