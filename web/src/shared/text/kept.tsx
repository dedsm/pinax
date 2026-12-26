import { useContext } from 'react'
import type { Piece } from '../../generated'
import { Button } from '../../ui'
import { showKept } from '../opening/opening'
import { Within } from './cut'

function toTheHeading(id: string | undefined) {
  const heading = id === undefined ? null : document.getElementById(id)
  if (!heading) return
  heading.tabIndex = -1
  heading.focus({ preventScroll: true })
}

export function Kept({ part }: Extract<Piece, { is: 'kept' }>) {
  const { named } = useContext(Within)
  return (
    <Button size="small" aria-describedby={named} onClick={() => void showKept(part).then(() => toTheHeading(named))}>
      Show
    </Button>
  )
}
