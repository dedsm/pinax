import { Activity, Suspense, use, useLayoutEffect, useSyncExternalStore } from 'react'
import { type Opened, type Visit, onVisits, visitsSeen } from './opening'
import { ClosedScreen } from './screens/closed'
import { DayScreen } from './screens/day'
import { PageScreen } from './screens/page'
import { ShutScreen } from './screens/shut'
import { Spinner } from './ui'

const APP = 'Pinax'

function screenOf(opened: Opened) {
  if (opened === 'missing') return <ClosedScreen title="Nothing here" says="No page of the store is at this address." />
  if ('day' in opened) return <DayScreen {...opened.day} />
  if ('page' in opened) return <PageScreen {...opened.page} />
  if ('locked' in opened) return <ClosedScreen title="Locked store" says={opened.locked} />
  if ('absent' in opened) return <ClosedScreen title="No store" says={opened.absent} />
  if ('unreadable' in opened) return <ClosedScreen title="Cannot be read" says={opened.unreadable} />
  return <ShutScreen why={opened.shut} />
}

const tabOf = (opened: Opened) => (typeof opened === 'object' && 'page' in opened && opened.page.tab) || APP

function Shown({ visit }: { visit: Visit }) {
  const opened = use(visit.opened)
  useLayoutEffect(() => {
    document.title = tabOf(opened)
    scrollTo(0, visit.top)
    visit.focused?.focus({ preventScroll: true })
  }, [opened, visit])
  return screenOf(opened)
}

export function App() {
  const { visits, at } = useSyncExternalStore(onVisits, visitsSeen)
  return [...visits].map(([place, visit]) => (
    <Activity key={visit.id} mode={place === at ? 'visible' : 'hidden'}>
      <Suspense fallback={<Spinner />}>
        <Shown visit={visit} />
      </Suspense>
    </Activity>
  ))
}
