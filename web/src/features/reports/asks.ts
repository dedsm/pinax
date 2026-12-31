import type { Answers } from '../../generated'
import { write } from '../../network'
import { asked } from '../../shared/answer'
import { saveOfARow } from '../../shared/saving/saving'

const theReport = (token: string, done: Answers['done']) => write('/api/reports/done', token, done)

export const putAway = (row: Element | null, id: string) => saveOfARow(row, (token) => theReport(token, { id }))

export async function answers(on: boolean) {
  const said = await asked<{ is: Answers['answered'] }['is']>('POST', '/api/reports/wanted', {
    on,
  } satisfies Answers['asks'])
  return typeof said === 'object' && 'stopped' in said ? said.stopped.said : null
}

export const closes = (at: string) => asked<unknown>('POST', '/api/reports/told', { at } satisfies Answers['read'])
