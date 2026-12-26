import { Activity, useLayoutEffect, useSyncExternalStore } from 'react'
import { pathAt } from './address'
import styles from './app.module.css'
import { type Lost, type Opened, type Visit, heardOut, onVisits, visitsSeen } from './opening'
import { stayInPlace } from './place'
import { ChangeDialog } from './screens/change'
import { ChangedScreen } from './screens/changed'
import { ClosedScreen, MissingScreen } from './screens/closed'
import { DayScreen } from './screens/day'
import { Foot } from './screens/foot'
import { Frame } from './screens/frame'
import { InboxScreen } from './screens/inbox'
import { ListScreen } from './screens/list'
import { PageScreen } from './screens/page'
import { ShutScreen } from './screens/shut'
import { SessionBeside, SessionsLost, Switch, useReturnFromSession } from './screens/sessions'
import { Stopped } from './screens/stopped'
import { TaskScreen } from './screens/task'
import { TasksScreen } from './screens/tasks'
import { WaitingScreen } from './screens/waiting'
import { onSessions, sessionsSeen } from './sessions'
import { isNarrow, onSize } from './window'

const APP = 'Pinax'

function screenOf(opened: Opened, { address, marked }: Visit, lost: Lost | null) {
  if (opened === 'missing') return <MissingScreen address={address} />
  if ('day' in opened) return <DayScreen words={opened.day} marked={marked && 'day' in marked ? marked.day : []} />
  if ('page' in opened)
    return <PageScreen {...(marked && 'page' in marked ? marked.page : opened.page)} address={address} />
  if ('list' in opened) return <ListScreen {...opened.list} />
  if ('tasks' in opened) return <TasksScreen {...opened.tasks} />
  if ('task' in opened) return <TaskScreen {...opened.task} address={address} />
  if ('changed' in opened) return <ChangedScreen {...opened.changed} />
  if ('inbox' in opened) return <InboxScreen {...opened.inbox} />
  if ('locked' in opened) return <ClosedScreen why="locked" closed={opened.locked} lost={lost} />
  if ('unlocking' in opened) return <ClosedScreen why="locked" closed={opened.unlocking} lost={lost} />
  if ('absent' in opened) return <ClosedScreen why="absent" closed={opened.absent} lost={lost} />
  if ('unreadable' in opened) return <ClosedScreen why="unreadable" closed={opened.unreadable} lost={lost} />
  return <ShutScreen why={opened.shut} />
}

function lineOver(opened: Opened, lost: Lost | null) {
  if (typeof opened !== 'object') return lost
  const isToldByItself = lost === 'unwatched' && ('absent' in opened || 'unlocking' in opened)
  return 'shut' in opened || isToldByItself ? null : lost
}

const narrows = (opened: Opened) =>
  typeof opened === 'object' &&
  ('day' in opened ||
    'list' in opened ||
    'tasks' in opened ||
    'changed' in opened ||
    'inbox' in opened ||
    ('page' in opened && 'plain' in opened.page.laid))

function tabOf(opened: Opened) {
  if (typeof opened !== 'object') return APP
  if ('list' in opened) return opened.list.title
  if ('tasks' in opened) return opened.tasks.title
  if ('task' in opened) return opened.task.title
  if ('changed' in opened) return opened.changed.title
  if ('inbox' in opened) return opened.inbox.title
  return ('page' in opened && opened.page.tab) || APP
}

function pageToWorkOn({ address, now }: Visit) {
  if (typeof now !== 'object' || now === null) return null
  const path = pathAt(address)
  if ('task' in now) return now.task.settles && { path, title: now.task.title }
  if (!('page' in now)) return null
  const { laid, title } = now.page
  return 'sheet' in laid && laid.sheet.review?.finished ? null : { path, title }
}

function Shown({ visit, opened, lost }: { visit: Visit; opened: Opened; lost: Lost | null }) {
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
      <Stopped why={lineOver(opened, lost)} at={visit.asOf} isNarrowed={narrows(opened)} />
      {screenOf(opened, visit, lost)}
    </>
  )
}

export function App() {
  const { visits, at, lost, opened, shuts } = useSyncExternalStore(onVisits, visitsSeen)
  const { shown, isInFront } = useSyncExternalStore(onSessions, sessionsSeen)
  const isAlone = useSyncExternalStore(onSize, isNarrow) && shown !== null
  const open = visits.get(at)
  const isStopped = lost === 'ended'
  useReturnFromSession(shown)
  return (
    <>
      <Frame visit={open} besideSession={shown !== null}>
        {isAlone && <Switch isInFront={isInFront} />}
        <div className={`${styles.Page} ${isAlone ? styles.Under : ''}`}>
          <div className={`${styles.Visits} ${isAlone && isInFront ? styles.Unseen : ''}`}>
            <SessionsLost stopped={isStopped} />
            <div>
              {[...visits].map(([place, visit]) => (
                <Activity key={visit.id} mode={place === at ? 'visible' : 'hidden'}>
                  {visit.now === null ? (
                    <WaitingScreen address={visit.address} />
                  ) : (
                    <Shown visit={visit} opened={visit.now} lost={lost} />
                  )}
                </Activity>
              ))}
            </div>
            {open && <Foot visit={open} opened={opened} shuts={shuts} />}
          </div>
          {shown && (
            <SessionBeside
              shown={shown}
              stopped={isStopped}
              isAlone={isAlone}
              beside={open ? pageToWorkOn(open) : null}
            />
          )}
        </div>
      </Frame>
      <ChangeDialog shuts={shuts} />
    </>
  )
}
