import type { ReactNode } from 'react'
import type { ComputerWords, Manual } from '../../generated'
import { Button, CheckCircleIcon, Heading, Label, PageLayout, SyncIcon, Text } from '../../ui'
import { isOffered } from '../start'
import { askToConnect, askToSync, places } from './boxes'
import styles from './computer.module.css'
import { type Connections, connectedIn, isOfHomeManager, saysOf } from './connected'

export const TITLE = 'Pinax on this computer'

interface PartProps {
  name: string
  at?: string
  beside?: ReactNode
  children?: ReactNode
}

const Part = ({ name, at, beside, children }: PartProps) => (
  <section className={styles.Part}>
    <div className={styles.Head}>
      <Heading as="h2" variant="small" className={styles.Name} tabIndex={-1} data-changes={at}>
        {name}
      </Heading>
      {beside}
    </div>
    {children}
  </section>
)

const Muted = ({ children }: { children: string }) => (
  <Text as="p" size="medium" className={styles.Muted}>
    {children}
  </Text>
)

const Asks = ({ children }: { children: string }) => (
  <Text as="p" size="medium" className={styles.Line}>
    {children}
  </Text>
)

const Good = ({ children }: { children: string }) => (
  <Text size="medium" className={styles.Good}>
    <CheckCircleIcon />
    {children}
  </Text>
)

function TheManual({ manual, version }: { manual: Manual; version: string }) {
  if ('newer' in manual)
    return (
      <Part name="Your agent's manual" at={places.manual}>
        <Asks>{manual.newer}</Asks>
      </Part>
    )
  if ('current' in manual)
    return (
      <Part name="Your agent's manual" at={places.manual} beside={<Good>Up to date</Good>}>
        <Muted>{manual.current}</Muted>
      </Part>
    )
  return (
    <Part
      name="Your agent's manual"
      at={places.manual}
      beside={
        <Button leadingVisual={SyncIcon} data-changes={places.sync} onClick={() => askToSync(version)}>
          Sync…
        </Button>
      }
    >
      <Asks>{manual.behind}</Asks>
    </Part>
  )
}

function Beside({ connections }: { connections: Connections }) {
  if (isOffered(connections))
    return (
      <Button data-changes={places.connect} onClick={() => askToConnect(connections)}>
        Connect…
      </Button>
    )
  if (isOfHomeManager(connections)) return <Label>By Home Manager</Label>
  const connected = connectedIn(connections)
  return connected !== null && <Good>{connected}</Good>
}

export const ComputerScreen = ({ version, manual, connections }: ComputerWords) => (
  <PageLayout containerWidth="medium">
    <PageLayout.Header>
      <Heading as="h1">{TITLE}</Heading>
      <Text as="p" className={styles.Muted}>
        What is installed here, and what it is connected to.
      </Text>
    </PageLayout.Header>
    <PageLayout.Content>
      <div className={styles.Parts}>
        <Part name={`Pinax ${version}`}>
          <Muted>This is the Pinax installed on this computer.</Muted>
        </Part>
        <TheManual manual={manual} version={version} />
        <Part name="Connected" at={places.connected} beside={<Beside connections={connections} />}>
          <Muted>{saysOf(connections)}</Muted>
        </Part>
      </div>
    </PageLayout.Content>
  </PageLayout>
)
