import { Text } from '../../ui'
import { Muted } from './card'
import styles from './start.module.css'
import { type Connections, namesOf } from './steps'

interface FactProps {
  of: string
  name: string
  says: string
  also?: string | null
}

export const Fact = ({ of, name, says, also = null }: FactProps) => (
  <>
    <Text as="dt" size="large" className={styles.Of}>
      {of}
    </Text>
    <dd className={styles.Fact}>
      <Text as="div" size="large">
        {name}
      </Text>
      <Muted>{says}</Muted>
      {also !== null && <Muted>{also}</Muted>}
    </dd>
  </>
)

export function Connected({ connections }: { connections: Connections }) {
  const agents = namesOf(connections, 'connected')
  const hasReminders = connections.reminders === 'connected'
  const ofAnother =
    hasReminders && connections.reminds_of !== null
      ? `The reminders are of the brain in ${connections.reminds_of}, not of this one`
      : null
  if (agents.length === 0 && !hasReminders)
    return <Fact of="Connected" name="Nothing yet" says="To do it later, run pinax setup in the program Terminal" />
  if (agents.length === 0)
    return (
      <Fact
        of="Connected"
        name="Reminders"
        says={`This computer looks every ${connections.every_minutes} minutes, also while Pinax is closed`}
        also={ofAnother}
      />
    )
  return (
    <Fact
      of="Connected"
      name={`${agents.join(' and ')}${hasReminders ? ', and reminders' : ''}`}
      says={`A ${agents.join(' or ')} that is open now knows of it once you start it again`}
      also={ofAnother}
    />
  )
}
