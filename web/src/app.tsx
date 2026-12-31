import { Activity, useLayoutEffect, useSyncExternalStore } from 'react'
import styles from './app.module.css'
import * as changed from './features/changed'
import * as computer from './features/computer'
import * as day from './features/day'
import * as find from './features/find'
import * as inbox from './features/inbox'
import * as lists from './features/lists'
import * as meetings from './features/meetings'
import * as pages from './features/page'
import * as privacy from './features/privacy'
import * as reports from './features/reports'
import * as sessions from './features/sessions'
import * as firstStart from './features/start'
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
import { follower as saving, tellOnceNoBoxComes } from './shared/saving/saving'
import { BesideASession } from './shared/sheet/sheet'
import { isNarrow, onSize } from './shared/window'

const APP = 'Pinax'

const KINDS: Kinds = {
  ...closedKinds,
  ...day.kinds,
  ...changed.kinds,
  ...pages.kinds,
  ...lists.kinds,
  ...inbox.kinds,
  ...tasks.kinds,
  ...computer.kinds,
  ...reports.kinds,
  ...firstStart.kinds,
}

const BOXES: Drawn = { ...meetings.boxes, ...inbox.boxes, ...tasks.boxes, ...work.boxes, ...computer.boxes }

export const start = () =>
  open({
    kinds: KINDS,
    places: [day.place, lists.place, tasks.place, computer.place, reports.place, pages.place],
    followers: [sessions.follower, meetings.follower, changed.follower, saving, inbox.follower],
  })

function lineOver(opened: Opened, lost: Lost | null) {
  return lost && ofKind(opened, ({ isToldByItself }) => isToldByItself?.(lost)) ? null : lost
}

function pageToWorkOn({ address, now }: Visit) {
  const title = ofKind(now, ({ worksOn }, words) => worksOn?.(words)) ?? null
  return title === null ? null : { path: pathAt(address), title }
}

interface ShownProps {
  visit: Visit
  opened: Opened
  lost: Lost | null
  isHidden: boolean
  isAlone: boolean
}

function Shown({ visit, opened, lost, isHidden, isAlone }: ShownProps) {
  const { id, top, focused, kept, told, address, asOf } = visit
  useLayoutEffect(() => {
    scrollTo(0, top)
    focused?.focus({ preventScroll: true })
  }, [id, top, focused])
  useLayoutEffect(() => {
    document.title = (!isAlone && ofKind(opened, ({ tab }, words) => tab?.(words))) || APP
  }, [opened, isAlone])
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
        <MissingScreen address={address} isHidden={isHidden} />
      ) : (
        ofKind(opened, ({ draw }, words) => draw(words, visit, lost))
      )}
    </>
  )
}

export function App() {
  const { visits, at, lost, opened, shuts, isHidden, alone, turns } = useSyncExternalStore(onVisits, visitsSeen)
  const { shown, held, isInFront } = useSyncExternalStore(sessions.onSessions, sessions.sessionsSeen)
  const isUpdating = useSyncExternalStore(computer.onUpdate, computer.isUpdating)
  const isAlone = useSyncExternalStore(onSize, isNarrow) && shown !== null
  const visit = visits.get(at)
  const isStopped = lost === 'ended'
  const page = visit ? pageToWorkOn(visit) : null
  sessions.useReturnFromSession(shown)
  useLayoutEffect(() => {
    if (turns > 0) document.title = APP
  }, [turns])
  useLayoutEffect(tellOnceNoBoxComes, [visit, lost])
  return (
    <BesideASession value={shown !== null}>
      <Frame
        visit={visit}
        turns={turns}
        isAlone={alone !== null}
        privacy={
          isHidden !== null && (
            <privacy.PrivacyMenu
              isHidden={isHidden}
              isAlone={alone !== null}
              address={visit?.address ?? ''}
              title={page?.title ?? null}
            />
          )
        }
        sessions={<sessions.SessionsMenu />}
        hasSessions={shown !== null || (held ?? []).length > 0}
        finds={find.FindScreen}
        captures={inbox.askToCapture}
        updates={isUpdating ? null : () => void computer.update()}
      >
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
                    <Shown
                      visit={visit}
                      opened={visit.now}
                      lost={lost}
                      isHidden={isHidden === true}
                      isAlone={alone !== null}
                    />
                  )}
                </Activity>
              ))}
            </div>
            {visit && <Foot visit={visit} opened={opened} shuts={shuts} since={<pages.Since visit={visit} />} />}
          </div>
          {shown && <sessions.SessionBeside shown={shown} stopped={isStopped} isAlone={isAlone} beside={page} />}
        </div>
      </Frame>
      <AskedBox boxes={BOXES} shuts={shuts} />
    </BesideASession>
  )
}
