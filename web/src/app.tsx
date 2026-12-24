import { Activity, Suspense, use, useLayoutEffect, useSyncExternalStore } from 'react'
import styles from './app.module.css'
import type { Answers } from './generated'
import { type Opened, type Visit, heardOut, onVisits, visitsSeen } from './opening'
import { stayInPlace } from './place'
import { ClosedScreen } from './screens/closed'
import { DayScreen } from './screens/day'
import { Frame } from './screens/frame'
import { ListScreen } from './screens/list'
import { News } from './screens/news'
import { PageScreen } from './screens/page'
import { ShutScreen } from './screens/shut'
import { SessionsPanel } from './screens/sessions'
import { onSessions, sessionsSeen } from './sessions'
import { Spinner } from './ui'

const APP = 'Pinax'

function screenOf(opened: Opened, marked: Answers['followed']['marked']) {
  if (opened === 'missing') return <ClosedScreen title="Nothing here" says="No page of the store is at this address." />
  if ('day' in opened) return <DayScreen words={opened.day} marked={marked && 'day' in marked ? marked.day : []} />
  if ('page' in opened) return <PageScreen {...(marked && 'page' in marked ? marked.page : opened.page)} />
  if ('list' in opened) return <ListScreen {...opened.list} />
  if ('locked' in opened) return <ClosedScreen title="Locked store" says={opened.locked} />
  if ('unlocking' in opened) return <ClosedScreen title="Locked store" says={opened.unlocking} />
  if ('absent' in opened) return <ClosedScreen title="No store" says={opened.absent} />
  if ('unreadable' in opened) return <ClosedScreen title="Cannot be read" says={opened.unreadable} />
  return <ShutScreen why={opened.shut} />
}

function tabOf(opened: Opened) {
  if (typeof opened !== 'object') return APP
  if ('list' in opened) return opened.list.title
  return ('page' in opened && opened.page.tab) || APP
}

function Shown({ visit, following }: { visit: Visit; following: boolean }) {
  const opened = visit.now ?? use(visit.opened)
  const { id, top, focused, kept, told } = visit
  useLayoutEffect(() => {
    scrollTo(0, top)
    focused?.focus({ preventScroll: true })
  }, [id, top, focused])
  useLayoutEffect(() => {
    document.title = tabOf(opened)
  }, [opened])
  useLayoutEffect(() => {
    if (kept) stayInPlace(kept)
  }, [kept])
  useLayoutEffect(() => {
    if (told) heardOut(visit)
  }, [told, visit])
  return (
    <>
      {screenOf(opened, visit.marked)}
      <News visit={visit} following={following} />
    </>
  )
}

export function App() {
  const { visits, at, following } = useSyncExternalStore(onVisits, visitsSeen)
  const { shown } = useSyncExternalStore(onSessions, sessionsSeen)
  const open = visits.get(at)
  return (
    <Frame visit={open} besideSession={shown !== null}>
      <div className={shown ? styles.Beside : undefined}>
        {open && <SessionsPanel visit={open} />}
        <div className={styles.Visits}>
          {[...visits].map(([place, visit]) => (
            <Activity key={visit.id} mode={place === at ? 'visible' : 'hidden'}>
              <Suspense fallback={<Spinner />}>
                <Shown visit={visit} following={following} />
              </Suspense>
            </Activity>
          ))}
        </div>
      </div>
    </Frame>
  )
}
