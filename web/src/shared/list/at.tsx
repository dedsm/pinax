import type { ReactNode } from 'react'
import type { AtRight, Presses } from '../../generated'
import { AlertIcon, CalendarIcon, Text } from '../../ui'
import styles from './at.module.css'

const PRESSES: Record<Presses, { look: string | undefined; icon: ReactNode }> = {
  late: { look: styles.Late, icon: <AlertIcon /> },
  soon: { look: styles.Soon, icon: <CalendarIcon /> },
  nothing: { look: styles.Muted, icon: null },
}

export const Since = ({ said, presses }: AtRight) => (
  <Text size="medium" className={PRESSES[presses].look}>
    {said}
  </Text>
)

export const At = ({ said, presses }: AtRight) => (
  <Text
    size="medium"
    weight={presses === 'nothing' ? 'normal' : 'semibold'}
    className={`${styles.At} ${PRESSES[presses].look}`}
  >
    {PRESSES[presses].icon}
    <span>{said}</span>
  </Text>
)
