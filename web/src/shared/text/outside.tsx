import type { ReactNode } from 'react'
import { Link } from '../../ui'

export const Outside = ({ to, children }: { to: string; children: ReactNode }) => (
  <Link href={to} inline target="_blank" rel="noreferrer">
    {children}
  </Link>
)
