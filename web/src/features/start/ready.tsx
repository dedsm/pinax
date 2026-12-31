import { toTheDay } from '../../history'
import { AlertIcon, CheckCircleIcon, KeyIcon } from '../../ui'
import { Box } from './box'
import { Card, Guide, Muted, Says } from './card'
import { useConnecting } from './connect'
import { folderOf } from './folder'
import { Note } from './notes'
import styles from './start.module.css'
import type { Connections, ReadyStore } from './steps'

const REMINDS = 'With a notification of this computer, also while Pinax is closed.'

const ofAnother = (place: string | null) =>
  place === null
    ? ''
    : ` It is for the brain in ${place}, and none for this one, which PINAX_DIR or --store names for this run alone.`

const MORE_USEFUL = [
  '',
  ' One thing makes it more useful here. Untick it if you do not want it.',
  ' Two things make it more useful here. Untick what you do not want.',
]

interface ReadyProps {
  title: string
  ready: ReadyStore
  stood: Connections | null
  isMadeHere?: boolean
  hasNoCopy?: boolean
}

export function Ready({ title, ready: { place, named }, stood, isMadeHere = false, hasNoCopy = false }: ReadyProps) {
  const connecting = useConnecting(stood, toTheDay)
  const { isBusy, hasFailed, isUnanswered, isAnyWanted, without, connect, agents, reminders, failures } = connecting
  const folder = folderOf(place)
  const where = `in the folder ${folder?.name}, in ${folder?.within}.`
  const isAgain = hasFailed || isUnanswered
  const boxes = Number(agents.names.length > 0) + Number(reminders !== null)
  return (
    <Card
      icon={<CheckCircleIcon size={24} />}
      tone="good"
      title={title}
      beside={isAgain ? { name: without, go: toTheDay } : undefined}
      then={{ name: isAgain ? 'Try again' : 'Go to your day', go: isAnyWanted ? connect : toTheDay }}
      isBusy={isBusy}
    >
      {failures}
      <Says>{isAgain ? `Your brain is ${where}` : `It is ${where}${MORE_USEFUL[boxes] ?? ''}`}</Says>
      {boxes > 0 && (
        <div className={styles.Ways}>
          {agents.names.length > 0 && (
            <Box
              {...agents}
              name={`Let ${agents.names.join(' and ')} use your brain`}
              says={`What ${agents.names.length > 1 ? 'each' : 'it'} reads there goes to the company that makes it.`}
              isBusy={isBusy}
            />
          )}
          {reminders && (
            <Box
              {...reminders}
              name="Remind me when something is due"
              says={`${REMINDS}${ofAnother(reminders.of)}`}
              isBusy={isBusy}
            />
          )}
        </div>
      )}
      {isMadeHere && (
        <ul className={styles.Notes}>
          <Note icon={<AlertIcon />}>
            <strong>Your pages are on this computer alone.</strong> Keep a second copy online when you can: the guide{' '}
            <Guide to="second">Use Pinax on a second machine</Guide> says how.
          </Note>
          {hasNoCopy && (
            <Note icon={<KeyIcon />}>
              <strong>Its key is on this computer alone.</strong> Without a copy of it, nobody can open your brain on
              another one. The guide <Guide to="key">on keeping its key</Guide> says how to save one later.
            </Note>
          )}
        </ul>
      )}
      {named && (
        <div className={styles.After}>
          <Muted size="large">
            {`The history of your brain carries the name ${named.name} and the address ${named.address}. If you keep a copy online one day, whoever can reach it there can read them.`}
          </Muted>
        </div>
      )}
    </Card>
  )
}
