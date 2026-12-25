import type { ReactNode } from 'react'
import { ArrowRightIcon, Text } from '../ui'
import styles from './lead.module.css'

interface LeadProps {
  label?: string | null
  icon?: ReactNode
  children: ReactNode
}

export const Lead = ({ label = null, icon = <ArrowRightIcon />, children }: LeadProps) => (
  <div className={styles.Lead}>
    <span className={styles.Icon}>{icon}</span>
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
