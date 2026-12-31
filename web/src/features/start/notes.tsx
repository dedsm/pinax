import type { ReactNode } from 'react'
import { Says } from './card'
import styles from './start.module.css'

export const Note = ({ icon, children }: { icon: ReactNode; children: ReactNode }) => (
  <li className={styles.Note}>
    <span className={styles.Sign}>{icon}</span>
    <Says>{children}</Says>
  </li>
)
