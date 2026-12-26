import { useLayoutEffect, useState } from 'react'
import { after } from '../../clock'
import { placeAt } from './offers'

const SHORT = 300

export function WaitingScreen({ address }: { address: string }) {
  const [isLate, setIsLate] = useState(false)
  useLayoutEffect(() => after(SHORT, () => setIsLate(true)), [])
  const { waits: Shape } = placeAt(address)
  return (
    isLate && (
      <section aria-label="Opening" aria-busy="true">
        <Shape />
      </section>
    )
  )
}
