import { type ReactNode, useEffect, useLayoutEffect, useState, useSyncExternalStore } from 'react'
import { type HtmlPortalNode, InPortal, OutPortal, createHtmlPortalNode } from 'react-reverse-portal'
import type { Session } from '../../generated'
import { pathAt } from '../../shared/address'
import { To } from '../../shared/opening/to'
import { signFor } from '../../shared/shortcuts'
import { Said, Words } from '../../shared/text/said'
import { onSize, widthNow } from '../../shared/window'
import {
  ActionList,
  ActionMenu,
  AlertIcon,
  Button,
  ButtonGroup,
  CircleSlashIcon,
  Dialog,
  DotFillIcon,
  Heading,
  IconButton,
  PageLayout,
  PlusIcon,
  ReplyIcon,
  ScreenFullIcon,
  ScreenNormalIcon,
  SegmentedControl,
  Spinner,
  TerminalIcon,
  Text,
  TriangleDownIcon,
  XIcon,
} from '../../ui'
import styles from './beside.module.css'
import {
  type Sessions,
  type Shown,
  bringForward,
  closeShown,
  endShown,
  failureOf,
  hideSession,
  isOver,
  isShownOf,
  isStarting,
  isToldToPrepare,
  isUnderway,
  listedAs,
  liveOf,
  moveShown,
  nameOf,
  onSessions,
  openLarge,
  openSession,
  prepare,
  putBack,
  returnFromSession,
  sessionsSeen,
  shownOf,
  startFrom,
  waitingOf,
  widen,
} from './sessions'
import { TerminalScreen } from './terminal'

const LOST = 'The sessions are no longer followed: reload the page.'
const OVER = 'This screen is no longer followed: open the session again.'
const STOPPED = 'Pinax has stopped: run `pinax web` again and open the address it prints.'
const NARROWEST = 320
const LEAST_OF_THE_PAGE = 320
const OPENED = 600

const useSessions = () => useSyncExternalStore(onSessions, sessionsSeen)

const STATES: Record<Session['state'], { icon: ReactNode; tone?: string }> = {
  'Waiting for you': { icon: <ReplyIcon />, tone: styles.Waits },
  Working: { icon: <Spinner size="small" srText={null} />, tone: styles.Muted },
  Running: { icon: <DotFillIcon className={styles.Good} />, tone: styles.Muted },
  Ended: { icon: <CircleSlashIcon />, tone: styles.Muted },
}

const Icon = ({ of }: { of: Session }) => (
  <span className={`${styles.Icon} ${STATES[of.state].tone ?? ''}`}>{STATES[of.state].icon}</span>
)

const Choice = ({ of, called, on }: { of: Session; called: string; on?: string }) => (
  <ActionList.Item onSelect={() => openSession(of.address)}>
    <Text weight={on === undefined ? undefined : 'semibold'}>{called}</Text>
    {on !== undefined && (
      <Text size="small" className={styles.Under}>
        {on}
      </Text>
    )}
    <ActionList.TrailingVisual>
      <span className={`${styles.Does} ${STATES[of.state].tone ?? ''}`}>
        <Icon of={of} />
        {` ${of.state}`}
      </span>
    </ActionList.TrailingVisual>
  </ActionList.Item>
)

function saidOf(waiting: number) {
  if (waiting === 0) return 'Sessions'
  return waiting === 1 ? '1 session waits for you' : `${waiting} sessions wait for you`
}

export function SessionsMenu() {
  const sessions = useSessions()
  const { held } = sessions
  if (!held?.length) return null
  const waiting = waitingOf(held)
  return (
    <div className={styles.Menu}>
      <ActionMenu>
        <ActionMenu.Button
          data-sessions
          variant="invisible"
          leadingVisual={TerminalIcon}
          labelWrap={false}
          className={waiting > 0 ? styles.Waiting : undefined}
        >
          {saidOf(waiting)}
        </ActionMenu.Button>
        <ActionMenu.Overlay align="end" width="large">
          <ActionList>
            {held.map((session) => {
              const [called, on] = listedAs(session, sessions)
              return <Choice key={session.address} of={session} called={called} on={on} />
            })}
          </ActionList>
        </ActionMenu.Overlay>
      </ActionMenu>
    </div>
  )
}

interface OfPageProps {
  address: string
  isFinished?: boolean
}

export function PageSessions({ address, isFinished = false }: OfPageProps) {
  const sessions = useSessions()
  const page = pathAt(address)
  if (sessions.held === null || sessions.missing !== null || isShownOf(sessions, page)) return null
  const [first, ...others] = liveOf(sessions, page)
  if (!first)
    return isFinished ? null : (
      <Button data-sessions leadingVisual={TerminalIcon} onClick={() => startFrom(page)}>
        Start a session
      </Button>
    )
  const show = (
    <Button data-sessions leadingVisual={TerminalIcon} onClick={() => openSession(first.address)}>
      Show the session
    </Button>
  )
  if (isFinished && others.length === 0) return show
  return (
    <ButtonGroup>
      {show}
      <ActionMenu>
        <ActionMenu.Anchor>
          <IconButton icon={TriangleDownIcon} aria-label="More sessions of this page" />
        </ActionMenu.Anchor>
        <ActionMenu.Overlay align="end" width="medium">
          <ActionList>
            {others.map((session) => (
              <ActionList.Item key={session.address} onSelect={() => openSession(session.address)}>
                <ActionList.LeadingVisual>
                  <Icon of={session} />
                </ActionList.LeadingVisual>
                {session.name}
                <ActionList.TrailingVisual>
                  <span className={STATES[session.state].tone}>{` ${session.state}`}</span>
                </ActionList.TrailingVisual>
              </ActionList.Item>
            ))}
            {!isFinished && others.length > 0 && <ActionList.Divider />}
            {!isFinished && (
              <ActionList.Item onSelect={() => startFrom(page)}>
                <ActionList.LeadingVisual>
                  <PlusIcon />
                </ActionList.LeadingVisual>
                Start another
              </ActionList.Item>
            )}
          </ActionList>
        </ActionMenu.Overlay>
      </ActionMenu>
    </ButtonGroup>
  )
}

export function PrepareButton({ address }: { address: string }) {
  const { held, missing } = useSessions()
  if (held === null || missing !== null) return null
  const page = pathAt(address)
  return (
    <Button
      variant="invisible"
      size="small"
      leadingVisual={TerminalIcon}
      loading={isToldToPrepare(page)}
      onClick={() => prepare(page)}
    >
      Prepare with an agent
    </Button>
  )
}

const Failed = ({ why, className }: { why: string; className?: string }) => (
  <Text as="p" size="medium" className={`${styles.Failed} ${className ?? ''}`}>
    <span className={styles.Icon}>
      <AlertIcon />
    </span>
    <span>
      <Words text={why} />
    </span>
  </Text>
)

export function NotStarted({ address }: { address: string }) {
  const { unstarted } = useSessions()
  return (
    <div aria-live="polite">
      {unstarted?.page === pathAt(address) && <Failed why={unstarted.why} className={styles.Unstarted} />}
    </div>
  )
}

export const useWhyOff = () => useSessions().missing

export const SessionsOff = ({ why }: { why: string }) => (
  <section>
    <Heading as="h2" variant="small" className={styles.Off}>
      Agent sessions are off
    </Heading>
    <Text as="p" size="medium" className={styles.Why}>
      <Words text={`${why} Everything else works without it.`} />
    </Text>
  </section>
)

export const SessionsLost = ({ stopped }: { stopped: boolean }) =>
  useSessions().lost &&
  !stopped && (
    <div className={styles.Lost}>
      <Said text={LOST} />
    </div>
  )

export function Switch({ isInFront }: { isInFront: boolean }) {
  const waits = shownOf(useSessions())?.state === 'Waiting for you'
  return (
    <div className={styles.Switch}>
      <SegmentedControl aria-label="Page or session" fullWidth onChange={(at) => bringForward(at === 1)}>
        <SegmentedControl.Button selected={!isInFront}>Page</SegmentedControl.Button>
        <SegmentedControl.Button selected={isInFront} leadingVisual={TerminalIcon}>
          {waits ? 'Session, waiting for you' : 'Session'}
        </SegmentedControl.Button>
      </SegmentedControl>
    </div>
  )
}

const toTheCross = () => document.querySelector<HTMLElement>('[data-hides-session]')?.focus()

function EndDialog({ program, leave }: { program: string; leave: () => void }) {
  const end = () => {
    leave()
    void endShown().then(toTheCross)
  }
  return (
    <Dialog
      title="End this session?"
      width="large"
      className={styles.Ending}
      onClose={leave}
      footerButtons={[
        { content: 'End the session', onClick: end },
        { content: 'Keep it running', autoFocus: true, onClick: leave },
      ]}
    >
      <Text as="p" className={styles.Asked}>
        {program} stops, and what it was doing is left as it is. What it wrote in the store stays.
      </Text>
    </Dialog>
  )
}

function WorkingOn({ page }: { page: string | null }) {
  const { titles, unread } = useSessions()
  if (page === null) return 'Working on your day'
  if (unread.has(page)) return 'Working on a page that cannot be read'
  return (
    <>
      Working on <To path={page}>{titles.get(page) ?? page}</To>
    </>
  )
}

function calledIn(sessions: Sessions) {
  const session = shownOf(sessions)
  if (session) return nameOf(session, sessions)
  return isStarting(sessions) ? 'Starting…' : 'Session'
}

interface PageBeside {
  path: string
  title: string
}

interface OpenedProps {
  shown: Shown
  stopped: boolean
  isAlone: boolean
  beside: PageBeside | null
}

function Opened({ shown, stopped, isAlone, beside }: OpenedProps) {
  const [isAsked, setAsked] = useState(false)
  const sessions = useSessions()
  const session = shownOf(sessions)
  const hasEnded = isOver(sessions)
  const state = hasEnded ? 'Ended' : session?.state
  const isListed = session !== null && sessions.held?.includes(session)
  const failure = failureOf(sessions)
  const name = calledIn(sessions)
  const isCut = shown.over && shown.why === null && !hasEnded
  return (
    <div className={styles.Opened}>
      <div className={styles.Bar}>
        <TerminalIcon />
        <Text size="medium" weight="semibold" className={styles.Name} title={name}>
          {name}
        </Text>
        {state && (
          <span className={`${styles.State} ${STATES[state].tone ?? ''}`}>
            {STATES[state].icon}
            <Text size="medium">{state}</Text>
          </span>
        )}
        <div className={styles.Acts}>
          {session && !hasEnded && (
            <Button size="small" loading={isUnderway(sessions, 'end')} onClick={() => setAsked(true)}>
              End the session
            </Button>
          )}
          {!isAlone && (
            <IconButton
              icon={shown.isLarge ? ScreenNormalIcon : ScreenFullIcon}
              size="small"
              variant="invisible"
              aria-label={shown.isLarge ? 'Put it back beside the page' : 'Open it large'}
              onClick={shown.isLarge ? putBack : openLarge}
            />
          )}
          <IconButton
            data-hides-session
            icon={XIcon}
            size="small"
            variant="invisible"
            aria-label={hasEnded ? 'Close the session' : 'Hide the session'}
            onClick={hasEnded ? closeShown : hideSession}
          />
        </div>
        {session && (
          <div className={styles.On}>
            <Text size="medium" className={styles.Of}>
              <WorkingOn page={session.page} />
            </Text>
            {beside !== null && beside.path !== session.page && !hasEnded && (
              <div className={styles.Move}>
                {isAlone && (
                  <Text size="medium" className={`${styles.Of} ${styles.Muted}`}>
                    This page is {beside.title}
                  </Text>
                )}
                <Button
                  size="small"
                  loading={isUnderway(sessions, 'move')}
                  className={isAlone ? styles.UnderEnd : styles.UnderEndOfThree}
                  onClick={() => moveShown(beside.path)}
                >
                  Work on this page
                </Button>
              </div>
            )}
          </div>
        )}
      </div>
      <div aria-live="polite">{failure !== null && <Failed why={failure.why} className={styles.Refused} />}</div>
      {isAsked && session && !hasEnded && <EndDialog program={session.program} leave={() => setAsked(false)} />}
      <div className={styles.Inside}>
        {shown.why !== null && <Said text={shown.why} />}
        {isCut && <Said text={stopped ? STOPPED : OVER} />}
        {(shown.why === null || shown.address !== null) && <TerminalScreen shown={shown} leave={toTheCross} />}
      </div>
      {isListed && (
        <Text as="p" size="small" className={styles.Foot}>
          <span>
            Same session in a terminal: <code>{session.attach}</code>
          </span>
          <span>
            <kbd>{signFor('leave')}</kbd> leaves its screen
          </span>
          {session.outside !== null && <span>{session.outside}</span>}
        </Text>
      )}
    </div>
  )
}

const SESSIONS = 'Agent sessions'

const movable = () => createHtmlPortalNode({ attributes: { class: styles.Through ?? '' } })

function Large({ name, session }: { name: string; session: HtmlPortalNode }) {
  return (
    <Dialog
      onClose={putBack}
      width="calc(100vw - 2 * var(--base-size-80))"
      className={styles.Large}
      renderHeader={({ dialogLabelId }) => (
        <span id={dialogLabelId} hidden>
          {name}
        </span>
      )}
      renderBody={() => (
        <section aria-label={SESSIONS} className={styles.Layout}>
          <OutPortal node={session} />
        </section>
      )}
    />
  )
}

export function SessionBeside(opened: OpenedProps) {
  const { shown, isAlone } = opened
  const sessions = useSessions()
  const { isInFront, width } = sessions
  const [through] = useState(movable)
  const widest = Math.max(NARROWEST, useSyncExternalStore(onSize, widthNow) - LEAST_OF_THE_PAGE)
  const place = isInFront ? styles.Front : styles.Behind
  const isLarge = shown.isLarge && !isAlone
  const isNarrowed = shown.isLarge && isAlone
  useEffect(() => {
    if (isNarrowed) putBack()
  }, [isNarrowed])
  return (
    <>
      <section aria-label={isLarge ? undefined : SESSIONS} className={isAlone ? place : styles.Beside}>
        <PageLayout containerWidth="full" padding="none" columnGap="none" rowGap="none" className={styles.Layout}>
          <PageLayout.Pane
            resizable
            divider={{ narrow: 'none', regular: 'line' }}
            width={{ min: `${NARROWEST}px`, default: `${OPENED}px`, max: `${widest}px` }}
            currentWidth={Math.min(width ?? OPENED, widest)}
            onResizeEnd={widen}
          >
            {!isLarge && <OutPortal node={through} />}
          </PageLayout.Pane>
        </PageLayout>
      </section>
      {isLarge && <Large name={calledIn(sessions)} session={through} />}
      <InPortal node={through}>
        <Opened {...opened} key={shown.id} />
      </InPortal>
    </>
  )
}

export function useReturnFromSession(shown: Shown | null) {
  useLayoutEffect(returnFromSession, [shown])
}
