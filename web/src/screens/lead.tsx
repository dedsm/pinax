import type { ReactNode } from 'react'
import { ArrowRightIcon, Text } from '../ui'
import styles from './lead.module.css'

export const Lead = ({ label, children }: { label: string | null; children: ReactNode }) => (
  <div className={styles.Lead}>
    <span className={styles.Icon}>
      <ArrowRightIcon />
    </span>
    <div className={styles.Said}>
      {label !== null && (
        <Text size="small" className={styles.Label}>
          {label}
        </Text>
      )}
      {children}
    </div>
  </div>
)
