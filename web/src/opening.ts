import type { Answers } from './generated'
import { exchange, theDay } from './network'
import { keepToken, keptToken } from './storage'

export type Shut = 'used' | 'no key' | 'ended' | 'silent'

export type Opened = Answers['screen'] | { shut: Shut }

const shut = (why: Shut): Opened => ({ shut: why })

function takenFromTheAddress() {
  const key = location.hash.slice(1)
  if (key) history.replaceState(null, '', location.pathname)
  return key
}

async function opened(): Promise<Opened> {
  const key = takenFromTheAddress()
  if (key) {
    const exchanged = await exchange(key)
    if (exchanged === 'refused') return shut('used')
    keepToken(exchanged.token)
  }
  const token = keptToken()
  if (!token) return shut('no key')
  const day = await theDay(token)
  return day === 'refused' ? shut('ended') : day
}

export function open() {
  addEventListener('hashchange', () => location.reload())
  return opened().catch(() => shut('silent'))
}
