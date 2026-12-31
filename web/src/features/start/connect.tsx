import { useState } from 'react'
import { Dialog } from '../../ui'
import { NO_ANSWER, connects } from './asks'
import { Box } from './box'
import { Says, Wrong } from './card'
import styles from './start.module.css'
import { type Connections, namesOf } from './steps'

const CLAUDE_CODE = 'Claude Code'

const saysOf = (agents: string[]) =>
  agents.length > 1
    ? 'They learn to use your brain: you can ask what you owe someone, or tell them to note something down. Each reads a page when it needs it, and sends what it read to the company that makes it.'
    : `It learns to use your brain: you can ask what you owe someone, or tell it to note something down. It reads a page when it needs it, and sends what it read to the company that makes it.${agents.includes(CLAUDE_CODE) ? ' If you have no Claude Code yet, it finds your brain once you install it.' : ''}`

const sentence = (why: string) => `${why.charAt(0).toUpperCase()}${why.slice(1)}`.replace(/\.?(\)?)\.?$/, '$1.')

const IN_THE_WAY =
  'Something is in the way. Put it right and try again, or go on, and do it later from the gear at the top right of any page.'

const NOT_TAKEN =
  'The timer the reminders run by is not there yet. Put right what is in the way and try again, or go on, and start them later from the gear at the top right of any page.'

function done(now: Connections) {
  const agents = namesOf(now, 'connected')
  return [
    ...(agents.length > 0 ? [`${agents.join(' and ')} ${agents.length > 1 ? 'are' : 'is'} connected.`] : []),
    ...(now.reminders === 'connected' ? ['The reminders are started.'] : []),
  ].join(' ')
}

function failuresOf(now: Connections) {
  const whys = now.agents.flatMap(({ stands }) => (typeof stands === 'object' ? [sentence(stands.failed)] : []))
  const agents =
    whys.length > 0
      ? [
          {
            title: `${namesOf(now, 'failed').join(' and ')} could not be connected`,
            says: IN_THE_WAY,
            detail: whys.join('\n'),
          },
        ]
      : []
  const reminders =
    typeof now.reminders === 'object'
      ? [{ title: 'The reminders could not be started', says: NOT_TAKEN, detail: sentence(now.reminders.failed) }]
      : []
  return [...agents, ...reminders]
}

type Then = () => void

export function useConnecting(first: Connections | null, then: Then) {
  const [now, setNow] = useState(first)
  const [wantsAgents, setWantsAgents] = useState(true)
  const [wantsReminders, setWantsReminders] = useState(true)
  const [isBusy, setBusy] = useState(false)
  const [isUnanswered, setUnanswered] = useState(false)
  const failures = now ? failuresOf(now) : []
  const hasFailed = failures.length > 0
  const agents = now ? namesOf(now, hasFailed ? 'failed' : 'offered') : []
  const reminders = now && (hasFailed ? typeof now.reminders === 'object' : now.reminders === 'offered') ? now : null
  const asked = { agents: agents.length > 0 && wantsAgents, reminders: reminders !== null && wantsReminders }

  const connect = async () => {
    setBusy(true)
    setUnanswered(false)
    try {
      const became = await connects(asked)
      if (failuresOf(became).length === 0) return then()
      setNow(became)
    } catch {
      setUnanswered(true)
    }
    setBusy(false)
  }
  return {
    isBusy,
    hasFailed,
    isUnanswered,
    isAnyWanted: asked.agents || asked.reminders,
    without: `Go on without ${agents.length === 1 && !reminders ? 'it' : 'them'}`,
    connect: () => void connect(),
    agents: { names: agents, isTicked: wantsAgents, tick: setWantsAgents },
    reminders: reminders && {
      of: reminders.reminds_of,
      everyMinutes: reminders.every_minutes,
      isTicked: wantsReminders,
      tick: setWantsReminders,
    },
    failures: (
      <div aria-live="polite" className={styles.Told}>
        {isUnanswered && <Wrong title="Pinax could not connect it" says={NO_ANSWER} />}
        {!isUnanswered &&
          now &&
          failures.map(({ title, says, detail }, at) => (
            <Wrong
              key={title}
              title={title}
              says={`${at === 0 ? `${done(now)} ` : ''}${says}`.trim()}
              detail={detail}
            />
          ))}
      </div>
    ),
  }
}

export function ConnectDialog({ first, close }: { first: Connections; close: () => void }) {
  const { isBusy, hasFailed, without, connect, agents, reminders, failures } = useConnecting(first, close)
  return (
    <Dialog
      title="Connect it to this computer"
      width="large"
      onClose={() => {
        if (!isBusy) close()
      }}
      footerButtons={[
        { content: hasFailed ? without : 'Not now', disabled: isBusy, onClick: close },
        { content: hasFailed ? 'Try again' : 'Connect', buttonType: 'primary', loading: isBusy, onClick: connect },
      ]}
    >
      <div className={styles.Parts}>
        {failures}
        {!hasFailed && (
          <Says>
            {agents.names.length === 0 || !reminders
              ? 'This makes your brain more useful here. Untick it if you do not want it.'
              : 'Two things make your brain more useful here. Untick what you do not want.'}
          </Says>
        )}
        <div className={styles.Ways}>
          {agents.names.length > 0 && (
            <Box {...agents} name={agents.names.join(' and ')} says={saysOf(agents.names)} isBusy={isBusy} />
          )}
          {reminders && (
            <Box
              {...reminders}
              name="Reminders"
              says={`This computer shows a notification when something in ${reminders.of === null ? 'your brain is due' : `the brain in ${reminders.of} is due, and none for this one, which PINAX_DIR or --store names for this run alone`}. It looks every ${reminders.everyMinutes} minutes, also while Pinax is closed, and tells nobody else.`}
              isBusy={isBusy}
            />
          )}
        </div>
      </div>
    </Dialog>
  )
}
