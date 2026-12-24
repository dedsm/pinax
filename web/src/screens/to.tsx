import type { MouseEvent, ReactNode } from 'react'
import { addressOf, go } from '../opening'
import { Link } from '../ui'

export function follow(event: MouseEvent<HTMLAnchorElement>) {
  if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
  event.preventDefault()
  go(event.currentTarget.pathname)
}

export const To = ({ path, inline, children }: { path: string; inline?: boolean; children: ReactNode }) => (
  <Link href={addressOf(path)} inline={inline} onClick={follow}>
    {children}
  </Link>
)
