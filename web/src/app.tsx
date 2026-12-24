import { use } from 'react'
import type { Opened } from './opening'
import { ClosedScreen } from './screens/closed'
import { DayScreen } from './screens/day'
import { ShutScreen } from './screens/shut'

export function App({ opened }: { opened: Promise<Opened> }) {
  const shown = use(opened)
  if ('day' in shown) return <DayScreen {...shown.day} />
  if ('locked' in shown) return <ClosedScreen title="Locked store" says={shown.locked} />
  if ('absent' in shown) return <ClosedScreen title="No store" says={shown.absent} />
  return <ShutScreen why={shown.shut} />
}
