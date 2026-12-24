import type { ReactNode } from 'react'
import type { Mark } from '../generated'
import { Details, Label } from '../ui'
import { Within } from './cut'
import styles from './mark.module.css'
import { Pieces } from './pieces'

export const Changed = () => <Label variant="attention">Changed just now</Label>

const Was = ({ says, was }: { says: ReactNode; was: Extract<Mark, { was: unknown }>['was'] }) => (
  <Details>
    <Details.Summary className={styles.Says}>{says}</Details.Summary>
    <div className={styles.Was}>
      <Within value={{ first: Infinity }}>
        <Pieces of={was} />
      </Within>
    </div>
  </Details>
)

export function Marked({ mark, page = '', children }: { mark: Mark | null; page?: string; children?: ReactNode }) {
  if (!mark) return children
  return (
    <div className={styles.Marked} data-marked={page}>
      {mark.how === 'gone' ? (
        <Was says={<Label>Removed just now</Label>} was={mark.was} />
      ) : (
        <>
          {children}
          {mark.how === 'new' ? <Changed /> : <Was says={<Changed />} was={mark.was} />}
        </>
      )}
    </div>
  )
}
