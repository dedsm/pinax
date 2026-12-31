import { useState, useSyncExternalStore } from 'react'
import { COMPUTER } from '../../shared/address'
import { onSide, readSide, sideSeen } from '../../shared/frame/side'
import { followTo } from '../../shared/opening/to'
import { Words } from '../../shared/text/said'
import { Banner } from '../../ui'
import { closes } from './asks'
import styles from './computer.module.css'
import { isUpdating, onUpdate, update } from './update'

export function NewerMessage() {
  const newer = useSyncExternalStore(onSide, sideSeen).words?.newer ?? null
  const [closed, setClosed] = useState<string | null>(null)
  const isUnderWay = useSyncExternalStore(onUpdate, isUpdating)
  if (isUnderWay || newer === null || newer.told || closed === newer.version) return null
  const close = () => {
    setClosed(newer.version)
    void closes(newer.version).then(readSide, () => {})
  }
  const opens = followTo(COMPUTER)
  return (
    <div className={styles.Message}>
      <Banner
        title={`Pinax ${newer.version} is out`}
        description={newer.new !== null && <Words text={newer.new} />}
        onDismiss={close}
        primaryAction={
          newer.updates ? (
            <Banner.PrimaryAction onClick={() => void update()}>Update</Banner.PrimaryAction>
          ) : (
            <Banner.PrimaryAction onClick={opens}>What is new</Banner.PrimaryAction>
          )
        }
        secondaryAction={newer.updates && <Banner.SecondaryAction onClick={opens}>What is new</Banner.SecondaryAction>}
      />
    </div>
  )
}
