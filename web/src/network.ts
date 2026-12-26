import type { Answers } from './generated'
import { host } from './history'

type Asked<T> = T | 'refused' | 'missing'

const NOTHING_YET = 204

export interface Line {
  say: (said: string | Uint8Array<ArrayBuffer>) => void
  end: () => void
}

export function line(
  token: string,
  path: string,
  heard: (said: string | ArrayBuffer) => void,
  ended: () => void,
): Line {
  const socket = new WebSocket(`ws://${host()}${path}`, ['pinax', token])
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

export async function ask<T>(...asked: Parameters<typeof send>): Promise<Asked<T>> {
  const { status, said } = await send(...asked)
  if (status === 403) return 'refused'
  if (status === 404) return 'missing'
  return (status === NOTHING_YET ? null : JSON.parse(said)) as T
}

export async function write(path: string, token: string, given: unknown): Promise<Answers['answered'] | 'refused'> {
  const { status, said } = await send('POST', path, token, given)
  return status === 403 ? 'refused' : (JSON.parse(said) as Answers['answered'])
}

export const inAQuery = (encoded: string) => encoded.replace(/[&+]/g, encodeURIComponent)
