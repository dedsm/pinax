import type { ComputerWords, Manual } from '../../generated'
import { Button, Heading, Label, PageLayout, SyncIcon, Text } from '../../ui'
import { isOffered } from '../start'
import { askToConnect, askToSync, places } from './boxes'
import styles from './computer.module.css'
import { type Connections, connectedIn, isOfHomeManager, saysOf } from './connected'
import { Words } from '../../shared/text/said'
import { ThePinax } from './newest'
import { Asks, Good, Muted, Part } from './part'
import { Updated } from './updated'

export const TITLE = 'Pinax on this computer'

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

export const ComputerScreen = ({ version, updated, newest, manual, connections }: ComputerWords) => (
  <PageLayout containerWidth="medium">
    <PageLayout.Header>
      <Heading as="h1">{TITLE}</Heading>
      <Text as="p" className={styles.Muted}>
        What is installed here, and what it is connected to.
      </Text>
    </PageLayout.Header>
    <PageLayout.Content>
      <div className={styles.Parts}>
        {updated !== null && <Updated {...updated} />}
        <ThePinax version={version} newest={newest} />
        <TheManual manual={manual} version={version} />
        <Part name="Connected" at={places.connected} beside={<Beside connections={connections} />}>
          <Muted>
            <Words text={saysOf(connections)} />
          </Muted>
        </Part>
      </div>
    </PageLayout.Content>
  </PageLayout>
)
