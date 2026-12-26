import { type ReactNode, useContext } from 'react'
import { News } from '../opening/news'
import type { Visit } from '../opening/visit'
import { ChangeLine } from '../saving/line'
import { BesideASession } from '../sheet/sheet'
import styles from './foot.module.css'

interface FootProps {
  visit: Visit
  opened: number
  shuts: number
  since: ReactNode
}

export function Foot({ visit, opened, shuts, since }: FootProps) {
  const isBeside = useContext(BesideASession)
  return (
    <div className={isBeside ? styles.Within : styles.Room}>
      <div className={styles.Foot}>
        <ChangeLine opened={opened} shuts={shuts} />
        {since}
        <News visit={visit} />
      </div>
    </div>
  )
}
