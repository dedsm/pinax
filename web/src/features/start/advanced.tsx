import type { ReactNode } from 'react'
import { ChevronRightIcon, Details, Text } from '../../ui'
import { Says } from './card'
import styles from './start.module.css'

interface AdvancedProps {
  says: string
  isOpen: boolean
  turns: (isOpen: boolean) => void
  children: ReactNode
}

export const Advanced = ({ says, isOpen, turns, children }: AdvancedProps) => (
  <Details open={isOpen} className={styles.Advanced} onToggle={(event) => turns(event.currentTarget.open)}>
    <Details.Summary className={`${styles.Note} ${styles.Shuts}`}>
      <span className={styles.Sign}>
        <ChevronRightIcon className={styles.Chevron} />
      </span>
      <div>
        <Text size="large" className={styles.Turn}>
          Advanced
        </Text>
        <Says>{says}</Says>
      </div>
    </Details.Summary>
    {isOpen && <div className={styles.Parts}>{children}</div>}
  </Details>
)
