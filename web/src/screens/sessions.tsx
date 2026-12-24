import { Suspense, use, useId, useSyncExternalStore } from 'react'
import type { Visit } from '../opening'
import { type Sessions, type Shown, hideSession, onSessions, openSession, sessionsSeen, startFrom } from '../sessions'
import { Button, Heading, Stack, Text } from '../ui'
import { Said } from './said'
import styles from './sessions.module.css'
import { TerminalScreen } from './terminal'

const LOST = 'The sessions are no longer followed: reload the page.'
const OVER = 'This screen is no longer followed: open the session again.'

function Here({ visit, held, missing }: Sessions & { visit: Visit }) {
  const opened = visit.now ?? use(visit.opened)
  if (typeof opened === 'string' || !('page' in opened)) return null
  if (missing !== null) return <Said text={missing} />
  if (held === null) return null
  return <Button onClick={() => startFrom(visit.address.slice(1))}>Start a session here</Button>
}

function Held({ held, shown }: Sessions) {
  const named = useId()
  if (!held?.length) return null
  return (
    <Stack direction="horizontal" align="center" gap="condensed" className={styles.Held}>
      <Heading as="h2" variant="small" id={named}>
        Sessions
      </Heading>
      <ul aria-labelledby={named} className={styles.List}>
        {held.map(({ address, name, state }) => (
          <li key={address} className={styles.Item}>
            <Button
              size="small"
              aria-current={address === shown?.address || undefined}
              onClick={() => openSession(address)}
            >
              {`${address} ${name}`}
            </Button>
            <Text size="small" className={styles.Muted}>
              {state}
            </Text>
          </li>
        ))}
      </ul>
    </Stack>
  )
}

function Opened({ held, shown }: { held: Sessions['held']; shown: Shown }) {
  const session = held?.find(({ address }) => address === shown.address)
  return (
    <>
      <Stack direction="horizontal" align="center" justify="space-between" gap="condensed">
        {session ? (
          <Text size="small" className={styles.Muted}>
            In a terminal: <code>{session.attach}</code>
          </Text>
        ) : (
          <span />
        )}
        <Button size="small" onClick={hideSession}>
          Hide
        </Button>
      </Stack>
      {shown.why !== null && <Said text={shown.why} />}
      {shown.over && shown.why === null && session?.state !== 'Ended' && <Said text={OVER} />}
      {(shown.why === null || shown.address !== null) && <TerminalScreen shown={shown} />}
    </>
  )
}

export function SessionsPanel({ visit }: { visit: Visit }) {
  const sessions = useSyncExternalStore(onSessions, sessionsSeen)
  const { held, shown, lost } = sessions
  return (
    <section aria-label="Agent sessions" className={shown ? styles.Open : undefined}>
      <div className={shown ? styles.Bar : `${styles.Bar} ${styles.Closed}`}>
        <Suspense fallback={null}>
          <Here {...sessions} visit={visit} />
        </Suspense>
        <Held {...sessions} />
        {lost && <Said text={LOST} />}
      </div>
      {shown && <Opened key={shown.id} held={held} shown={shown} />}
    </section>
  )
}
