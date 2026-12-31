import { Text } from '../../ui'
import { Muted } from './card'
import styles from './start.module.css'
import { type Connections, connectedIn, hasReminders, namesOf } from './steps'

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
  const agents = namesOf(connections, 'connected', 'configured')
  const name = connectedIn(connections)
  const ofAnother =
    hasReminders(connections) && connections.reminds_of !== null
      ? `The reminders are of the brain in ${connections.reminds_of}, not of this one`
      : null
  if (name === null)
    return <Fact of="Connected" name="Nothing yet" says="To do it later, press the gear at the top right of any page" />
  if (agents.length === 0)
    return (
      <Fact
        of="Connected"
        name={name}
        says={`This computer looks every ${connections.every_minutes} minutes, also while Pinax is closed`}
        also={ofAnother}
      />
    )
  return (
    <Fact
      of="Connected"
      name={name}
      says={`A ${agents.join(' or ')} that is open now knows of it once you start it again`}
      also={ofAnother}
    />
  )
}
