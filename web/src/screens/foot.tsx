import { useSyncExternalStore } from 'react'
import type { Visit } from '../opening'
import { onSessions, sessionsSeen } from '../sessions'
import { ChangeLine } from './change'
import styles from './foot.module.css'
import { News } from './news'

export function Foot({ visit, opened, shuts }: { visit: Visit; opened: number; shuts: number }) {
  const isBeside = useSyncExternalStore(onSessions, sessionsSeen).shown !== null
  return (
    <div className={isBeside ? styles.Within : styles.Room}>
      <div className={styles.Foot}>
        <ChangeLine opened={opened} shuts={shuts} />
        <News visit={visit} />
      </div>
    </div>
  )
}
