import { useState } from 'react'
import { Checkbox, FormControl, PlugIcon } from '../../ui'
import { NO_ANSWER, connects } from './asks'
import { Card, Says, Wrong } from './card'
import styles from './start.module.css'
import { type Connections, namesOf } from './steps'

const CLAUDE_CODE = 'Claude Code'

const saysOf = (agents: string[]) =>
  agents.length > 1
    ? 'They learn to use your brain: you can ask what you owe someone, or tell them to note something down. Each reads a page when it needs it, and sends what it read to the company that makes it.'
    : `It learns to use your brain: you can ask what you owe someone, or tell it to note something down. It reads a page when it needs it, and sends what it read to the company that makes it.${agents.includes(CLAUDE_CODE) ? ' If you have no Claude Code yet, it finds your brain once you install it.' : ''}`

const sentence = (why: string) => `${why.charAt(0).toUpperCase()}${why.slice(1)}`.replace(/\.?(\)?)\.?$/, '$1.')

const IN_THE_WAY = 'Put right what is in the way there and try again, or go on, and run pinax setup later.'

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
            says: [...whys, IN_THE_WAY].join(' '),
          },
        ]
      : []
  const reminders =
    typeof now.reminders === 'object'
      ? [{ title: 'The reminders could not be started', says: sentence(now.reminders.failed) }]
      : []
  return [...agents, ...reminders]
}

interface BoxProps {
  name: string
  says: string
  isTicked: boolean
  tick: (isTicked: boolean) => void
  isBusy: boolean
}

const Box = ({ name, says, isTicked, tick, isBusy }: BoxProps) => (
  <FormControl disabled={isBusy}>
    <Checkbox checked={isTicked} onChange={({ target }) => tick(target.checked)} />
    <FormControl.Label className={styles.Way}>{name}</FormControl.Label>
    <FormControl.Caption className={styles.Explains}>{says}</FormControl.Caption>
  </FormControl>
)

export function Connect({ first, then }: { first: Connections; then: (now: Connections) => void }) {
  const [now, setNow] = useState(first)
  const [wantsAgents, setWantsAgents] = useState(true)
  const [wantsReminders, setWantsReminders] = useState(true)
  const [isBusy, setBusy] = useState(false)
  const [isUnanswered, setUnanswered] = useState(false)
  const failures = failuresOf(now)
  const hasFailed = failures.length > 0
  const agents = namesOf(now, hasFailed ? 'failed' : 'offered')
  const hasReminders = hasFailed ? typeof now.reminders === 'object' : now.reminders === 'offered'
  const isOne = agents.length === 0 || !hasReminders

  const connect = async () => {
    setBusy(true)
    setUnanswered(false)
    try {
      const became = await connects({
        agents: agents.length > 0 && wantsAgents,
        reminders: hasReminders && wantsReminders,
      })
      if (failuresOf(became).length === 0) return then(became)
      setNow(became)
    } catch {
      setUnanswered(true)
    }
    setBusy(false)
  }
  return (
    <Card
      icon={<PlugIcon size={24} />}
      title="Connect it to this computer"
      aside="Next: your brain is ready."
      beside={{
        name: hasFailed ? `Go on without ${agents.length === 1 && !hasReminders ? 'it' : 'them'}` : 'Not now',
        go: () => then(now),
      }}
      then={{ name: hasFailed ? 'Try again' : 'Connect', go: () => void connect() }}
      isBusy={isBusy}
    >
      <div aria-live="polite" className={styles.Told}>
        {isUnanswered && <Wrong title="Pinax could not connect it" says={NO_ANSWER} />}
        {!isUnanswered &&
          failures.map(({ title, says }, at) => (
            <Wrong key={title} title={title} says={`${at === 0 ? `${done(now)} ` : ''}${says}`.trim()} />
          ))}
      </div>
      {!hasFailed && (
        <Says>
          {isOne
            ? 'This makes your brain more useful here. Untick it if you do not want it.'
            : 'Two things make your brain more useful here. Untick what you do not want.'}
        </Says>
      )}
      <div className={styles.Ways}>
        {agents.length > 0 && (
          <Box
            name={agents.join(' and ')}
            says={saysOf(agents)}
            isTicked={wantsAgents}
            tick={setWantsAgents}
            isBusy={isBusy}
          />
        )}
        {hasReminders && (
          <Box
            name="Reminders"
            says={`This computer shows a notification when something in ${now.reminds_of === null ? 'your brain is due' : `the brain in ${now.reminds_of} is due, and none for this one, which PINAX_DIR or --store names for this run alone`}. It looks every ${now.every_minutes} minutes, also while Pinax is closed, and tells nobody else.`}
            isTicked={wantsReminders}
            tick={setWantsReminders}
            isBusy={isBusy}
          />
        )}
      </div>
    </Card>
  )
}
