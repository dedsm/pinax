import { Activity, useLayoutEffect, useSyncExternalStore } from 'react'
import styles from './app.module.css'
import * as changed from './features/changed'
import * as day from './features/day'
import * as find from './features/find'
import * as inbox from './features/inbox'
import * as lists from './features/lists'
import * as meetings from './features/meetings'
import * as page from './features/page'
import * as sessions from './features/sessions'
import * as tasks from './features/tasks'
import * as work from './features/work'
import { pathAt } from './shared/address'
import { Foot } from './shared/frame/foot'
import { Frame } from './shared/frame/frame'
import { MissingScreen } from './shared/opening/closed'
import { closedKinds } from './shared/opening/kinds'
import { type Kinds, ofKind } from './shared/opening/offers'
import { heardOut, onVisits, open, visitsSeen } from './shared/opening/opening'
import { stayInPlace } from './shared/opening/place'
import { Stopped } from './shared/opening/stopped'
import type { Lost, Opened, Visit } from './shared/opening/visit'
import { WaitingScreen } from './shared/opening/waiting'
import { AskedBox, type Drawn } from './shared/saving/box'
import { BesideASession } from './shared/sheet/sheet'
import { isNarrow, onSize } from './shared/window'

const APP = 'Pinax'

const KINDS: Kinds = {
  ...closedKinds,
  ...day.kinds,
  ...changed.kinds,
  ...page.kinds,
  ...lists.kinds,
  ...inbox.kinds,
  ...tasks.kinds,
}

const BOXES: Drawn = { ...meetings.boxes, ...inbox.boxes, ...tasks.boxes, ...work.boxes }

export const start = () =>
  open({
    kinds: KINDS,
    places: [day.place, lists.place, tasks.place, page.place],
    followers: [sessions.follower, meetings.follower, changed.follower],
  })

function lineOver(opened: Opened, lost: Lost | null) {
  return lost && ofKind(opened, ({ isToldByItself }) => isToldByItself?.(lost)) ? null : lost
}

function pageToWorkOn({ address, now }: Visit) {
  const title = ofKind(now, ({ worksOn }, words) => worksOn?.(words)) ?? null
  return title === null ? null : { path: pathAt(address), title }
}

function Shown({ visit, opened, lost }: { visit: Visit; opened: Opened; lost: Lost | null }) {
  const { id, top, focused, kept, told, address, asOf } = visit
  useLayoutEffect(() => {
    scrollTo(0, top)
    focused?.focus({ preventScroll: true })
  }, [id, top, focused])
  useLayoutEffect(() => {
    document.title = ofKind(opened, ({ tab }, words) => tab?.(words)) || APP
  }, [opened])
  useLayoutEffect(() => {
    if (kept) stayInPlace(kept)
  }, [kept])
  useLayoutEffect(() => {
    if (told) heardOut(visit)
  }, [told, visit])
  return (
    <>
      <Stopped
        why={lineOver(opened, lost)}
        at={asOf}
        isNarrowed={ofKind(opened, (kind, words) => kind.isNarrow?.(words)) ?? false}
      />
      {opened === 'missing' ? (
        <MissingScreen address={address} />
      ) : (
        ofKind(opened, ({ draw }, words) => draw(words, visit, lost))
      )}
    </>
  )
}

export function App() {
  const { visits, at, lost, opened, shuts } = useSyncExternalStore(onVisits, visitsSeen)
  const { shown, isInFront } = useSyncExternalStore(sessions.onSessions, sessions.sessionsSeen)
  const isAlone = useSyncExternalStore(onSize, isNarrow) && shown !== null
  const visit = visits.get(at)
  const isStopped = lost === 'ended'
  sessions.useReturnFromSession(shown)
  return (
    <BesideASession value={shown !== null}>
      <Frame visit={visit} sessions={<sessions.SessionsMenu />} finds={find.FindScreen} captures={inbox.askToCapture}>
        {isAlone && <sessions.Switch isInFront={isInFront} />}
        <div className={`${styles.Page} ${isAlone ? styles.Under : ''}`}>
          <div className={`${styles.Visits} ${isAlone && isInFront ? styles.Unseen : ''}`}>
            <sessions.SessionsLost stopped={isStopped} />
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
            {visit && <Foot visit={visit} opened={opened} shuts={shuts} since={<page.Since visit={visit} />} />}
          </div>
          {shown && (
            <sessions.SessionBeside
              shown={shown}
              stopped={isStopped}
              isAlone={isAlone}
              beside={visit ? pageToWorkOn(visit) : null}
            />
          )}
        </div>
      </Frame>
      <AskedBox boxes={BOXES} shuts={shuts} />
    </BesideASession>
  )
}
