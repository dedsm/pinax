import type { ReactNode } from 'react'
import { ArrowRightIcon, Text } from '../../ui'
import styles from './lead.module.css'

interface LeadProps {
  label?: string | null
  icon?: ReactNode
  action?: ReactNode
  isOneLine?: boolean
  children: ReactNode
}

export const Lead = ({ label = null, icon = <ArrowRightIcon />, action, isOneLine = false, children }: LeadProps) => (
  <div className={isOneLine ? `${styles.Lead} ${styles.Single}` : styles.Lead}>
    <span className={styles.Icon}>{icon}</span>
    <div className={styles.Said}>
      {label !== null && (
        <Text size="small" className={styles.Label}>
          {label}
        </Text>
      )}
      {children}
    </div>
    {action && <div className={styles.Action}>{action}</div>}
  </div>
)
