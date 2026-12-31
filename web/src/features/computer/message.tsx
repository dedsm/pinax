import { useState, useSyncExternalStore } from 'react'
import { COMPUTER } from '../../shared/address'
import { onSide, readSide, sideSeen } from '../../shared/frame/side'
import { followTo } from '../../shared/opening/to'
import { Words } from '../../shared/text/said'
import { Banner } from '../../ui'
import { closes } from './asks'
import styles from './computer.module.css'

export function NewerMessage() {
  const newer = useSyncExternalStore(onSide, sideSeen).words?.newer ?? null
  const [closed, setClosed] = useState<string | null>(null)
  if (newer === null || newer.told || closed === newer.version) return null
  const close = () => {
    setClosed(newer.version)
    void closes(newer.version).then(readSide, () => {})
  }
  return (
    <div className={styles.Message}>
      <Banner
        title={`Pinax ${newer.version} is out`}
        description={newer.new !== null && <Words text={newer.new} />}
        onDismiss={close}
        secondaryAction={<Banner.SecondaryAction onClick={followTo(COMPUTER)}>What is new</Banner.SecondaryAction>}
      />
    </div>
  )
}
