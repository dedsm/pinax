import { type ReactNode, useLayoutEffect, useSyncExternalStore } from 'react'
import { pathAt } from '../address'
import type { Session } from '../generated'
import {
  type Shown,
  bringForward,
  hideSession,
  isShownOf,
  isStarting,
  liveOf,
  onSessions,
  openSession,
  returnFromSession,
  sessionsSeen,
  shownOf,
  startFrom,
  titleOf,
  waitingOf,
  widen,
} from '../sessions'
import {
  ActionList,
  ActionMenu,
  AlertIcon,
  Button,
  ButtonGroup,
  CheckCircleIcon,
  DotFillIcon,
  Heading,
  IconButton,
  PageLayout,
  PlusIcon,
  ReplyIcon,
  SegmentedControl,
  Spinner,
  TerminalIcon,
  Text,
  TriangleDownIcon,
  XIcon,
} from '../ui'
import { onSize, widthNow } from '../window'
import { Said, Words } from './said'
import styles from './sessions.module.css'
import { TerminalScreen } from './terminal'
import { To } from './to'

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
  Ended: { icon: <CheckCircleIcon className={styles.Done} />, tone: styles.Muted },
}

const Choice = ({ of, called }: { of: Session; called: string }) => (
  <ActionList.Item onSelect={() => openSession(of.address)}>
    <ActionList.LeadingVisual>
      <span className={`${styles.Icon} ${STATES[of.state].tone ?? ''}`}>{STATES[of.state].icon}</span>
    </ActionList.LeadingVisual>
    {called}
    <ActionList.TrailingVisual>
      <span className={STATES[of.state].tone}>{` ${of.state}`}</span>
    </ActionList.TrailingVisual>
  </ActionList.Item>
)

function saidOf(waiting: number) {
  if (waiting === 0) return 'Sessions'
  return waiting === 1 ? '1 session waits for you' : `${waiting} sessions wait for you`
}

export function SessionsMenu() {
  const { held, titles } = useSessions()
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
        <ActionMenu.Overlay align="end" width="medium">
          <ActionList>
            {held.map((session) => (
              <Choice key={session.address} of={session} called={titleOf(session, titles)} />
            ))}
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
              <Choice key={session.address} of={session} called={session.name} />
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

export function NotStarted({ address }: { address: string }) {
  const { unstarted } = useSessions()
  return (
    <div aria-live="polite">
      {unstarted?.page === pathAt(address) && (
        <Text as="p" size="medium" className={styles.Failed}>
          <span className={styles.Icon}>
            <AlertIcon />
          </span>
          <span>
            <Words text={unstarted.why} />
          </span>
        </Text>
      )}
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

interface OpenedProps {
  shown: Shown
  stopped: boolean
  address: string
}

function Opened({ shown, stopped, address }: OpenedProps) {
  const sessions = useSessions()
  const session = shownOf(sessions)
  const page = session?.page ?? null
  const title = page === null || page === pathAt(address) ? undefined : sessions.titles.get(page)
  const isCut = shown.over && shown.why === null && session?.state !== 'Ended'
  const leave = () => document.querySelector<HTMLElement>('[data-hides-session]')?.focus()
  return (
    <div className={styles.Opened}>
      <div className={styles.Bar}>
        <TerminalIcon />
        <Text size="medium" weight="semibold" className={styles.Program}>
          {session?.program ?? (isStarting(sessions) ? 'Starting…' : 'Session')}
        </Text>
        {session && (
          <span className={`${styles.State} ${STATES[session.state].tone ?? ''}`}>
            {STATES[session.state].icon}
            <Text size="medium">{session.state}</Text>
          </span>
        )}
        {page !== null && title !== undefined && (
          <Text size="medium" className={styles.Of}>
            <To path={page}>{title}</To>
          </Text>
        )}
        <IconButton
          data-hides-session
          icon={XIcon}
          size="small"
          variant="invisible"
          aria-label="Hide the session"
          className={styles.Hide}
          onClick={hideSession}
        />
      </div>
      <div className={styles.Inside}>
        {shown.why !== null && <Said text={shown.why} />}
        {isCut && <Said text={stopped ? STOPPED : OVER} />}
        {(shown.why === null || shown.address !== null) && <TerminalScreen shown={shown} leave={leave} />}
      </div>
      {session && sessions.held?.includes(session) && (
        <Text as="p" size="small" className={styles.Foot}>
          <span>
            Same session in a terminal: <code>{session.attach}</code>
          </span>
          <span>
            <kbd>Ctrl+Shift+L</kbd> leaves its screen
          </span>
        </Text>
      )}
    </div>
  )
}

interface BesideProps {
  shown: Shown
  stopped: boolean
  isAlone: boolean
  address: string
}

export function SessionBeside({ shown, stopped, isAlone, address }: BesideProps) {
  const { isInFront, width } = useSessions()
  const widest = Math.max(NARROWEST, useSyncExternalStore(onSize, widthNow) - LEAST_OF_THE_PAGE)
  const place = isInFront ? styles.Front : styles.Behind
  return (
    <section aria-label="Agent sessions" className={isAlone ? place : styles.Beside}>
      <PageLayout containerWidth="full" padding="none" columnGap="none" rowGap="none" className={styles.Layout}>
        <PageLayout.Pane
          resizable
          divider={{ narrow: 'none', regular: 'line' }}
          width={{ min: `${NARROWEST}px`, default: `${OPENED}px`, max: `${widest}px` }}
          currentWidth={Math.min(width ?? OPENED, widest)}
          onResizeEnd={widen}
        >
          <Opened key={shown.id} shown={shown} stopped={stopped} address={address} />
        </PageLayout.Pane>
      </PageLayout>
    </section>
  )
}

export function useReturnFromSession(shown: Shown | null) {
  useLayoutEffect(returnFromSession, [shown])
}
