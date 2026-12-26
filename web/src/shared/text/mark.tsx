import { type ReactNode, createContext, useContext } from 'react'
import type { Mark, Piece } from '../../generated'
import { Details, Label, Text } from '../../ui'
import { Within } from './cut'
import styles from './mark.module.css'
import { Pieces } from './pieces'

export const NEW = 'New'

export function lifted(holds: Piece[]): { mark: Mark | null; holds: Piece[] } {
  const [only] = holds
  return only?.is === 'marked' ? only : { mark: null, holds }
}

export const OfAPage = createContext(false)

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

const Before = ({ label, was }: { label: ReactNode; was: Extract<Mark, { was: unknown }>['was'] }) => (
  <div className={styles.Before} data-says>
    <span className={styles.Label}>{label}</span>
    <Was says={<Text size="medium">What it said before</Text>} was={was} />
  </div>
)

export const Added = ({ children }: { children: string }) => <Label variant="accent">{children}</Label>

function Told({ mark, added }: { mark: Mark; added: string }) {
  const isOfAPage = useContext(OfAPage)
  if (mark.how === 'new')
    return (
      <span data-says>
        <Added>{isOfAPage ? added : 'Changed just now'}</Added>
      </span>
    )
  const label =
    mark.how === 'gone' ? (
      <Label>{isOfAPage ? 'Removed' : 'Removed just now'}</Label>
    ) : (
      <Added>{isOfAPage ? 'Changed' : 'Changed just now'}</Added>
    )
  return isOfAPage ? <Before label={label} was={mark.was} /> : <Was says={label} was={mark.was} />
}

interface MarkedProps {
  mark: Mark | null
  page?: string
  added?: string
  children?: ReactNode
}

export function Marked({ mark, page = '', added = 'Just added', children }: MarkedProps) {
  if (!mark) return children
  return (
    <div className={`${styles.Marked} ${mark.how === 'gone' ? '' : styles.Barred}`} data-marked={page}>
      {mark.how !== 'gone' && children}
      <Told mark={mark} added={added} />
    </div>
  )
}
