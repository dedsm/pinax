import type { ReactNode } from 'react'
import { Text } from '../../ui'
import { Muted } from './card'
import styles from './start.module.css'

interface FactProps {
  of: string
  says: string | null
  children: ReactNode
}

export const Fact = ({ of, says, children }: FactProps) => (
  <dl className={styles.Facts}>
    <Text as="dt" size="large" className={styles.Of}>
      {of}
    </Text>
    <dd className={styles.Fact}>
      <Text as="div" size="large">
        {children}
      </Text>
      {says !== null && <Muted>{says}</Muted>}
    </dd>
  </dl>
)
