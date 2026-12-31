import { useContext } from 'react'
import type { Piece } from '../../generated'
import { keysOf } from '../keys'
import { Checkbox, Heading, Link, Text } from '../../ui'
import { To } from '../opening/to'
import { More, Within, useCut } from './cut'
import { Kept } from './kept'
import { Decisions, Steps } from './known'
import markStyles from './mark.module.css'
import { Marked } from './mark'
import styles from './pieces.module.css'
import { Topics } from './topics'

const HEADINGS = { 1: 'h2', 2: 'h2', 3: 'h3', 4: 'h4', 5: 'h5', 6: 'h6' } as const

const headingOf = (level: number) => HEADINGS[level as keyof typeof HEADINGS]

function isTicked(piece: Piece): boolean {
  if (piece.is === 'tick') return true
  if (piece.is === 'marked' && piece.mark.how === 'gone') return false
  const first = 'holds' in piece ? piece.holds[0] : undefined
  return first !== undefined && first.is !== 'list' && isTicked(first)
}

export const isMarked = (piece: Piece): boolean =>
  piece.is === 'marked' || ('holds' in piece && piece.holds.some(isMarked))

export const designed = styles.Designed

export const textOf = (pieces: Piece[]): string =>
  pieces
    .map((piece) =>
      'holds' in piece ? textOf(piece.holds) : 'text' in piece ? piece.text : piece.is === 'break' ? ' ' : '',
    )
    .join('')

function List({ start, holds }: Extract<Piece, { is: 'list' }>) {
  const { first } = useContext(Within)
  const { shown, ...more } = useCut(holds, first, isMarked)
  return (
    <>
      {start === null ? (
        <ul className={styles.List}>
          <Pieces of={shown} />
        </ul>
      ) : (
        <ol className={styles.List} start={start}>
          <Pieces of={shown} />
        </ol>
      )}
      <More {...more} />
    </>
  )
}

function Yet({ children }: { children: string }) {
  const { milestones } = useContext(Within)
  return (
    <Text
      as="p"
      size={milestones ? 'large' : 'medium'}
      className={`${styles.Paragraph} ${styles.Muted} ${milestones ? styles.Leading : ''}`}
    >
      {children}
    </Text>
  )
}

function Shown(piece: Piece) {
  switch (piece.is) {
    case 'text':
      return piece.text
    case 'code':
      return <code className={styles.Code}>{piece.text}</code>
    case 'break':
      return <br />
    case 'rule':
      return <hr className={styles.Rule} />
    case 'block':
      return (
        <pre className={styles.Block}>
          <code>
            <Pieces of={piece.holds} />
          </code>
        </pre>
      )
    case 'paragraph':
      return (
        <Text as="p" className={styles.Paragraph}>
          <Pieces of={piece.holds} />
        </Text>
      )
    case 'heading':
      return (
        <Heading as={headingOf(piece.level)} variant={piece.level > 2 ? 'small' : 'medium'} className={styles.Heading}>
          <Pieces of={piece.holds} />
        </Heading>
      )
    case 'quote':
      return (
        <blockquote className={styles.Quote}>
          <Pieces of={piece.holds} />
        </blockquote>
      )
    case 'list':
      return <List {...piece} />
    case 'steps':
      return <Steps {...piece} />
    case 'topics':
      return <Topics {...piece} />
    case 'kept':
      return <Kept {...piece} />
    case 'step':
    case 'topic':
      return <Pieces of={piece.holds} />
    case 'decision':
      return <Decisions of={[piece]} />
    case 'item':
      return (
        <li className={isTicked(piece) ? styles.Task : undefined}>
          <Pieces of={piece.holds} />
        </li>
      )
    case 'line':
      return <Pieces of={piece.holds} />
    case 'tick':
      return (
        <Checkbox
          checked={piece.done}
          disabled
          readOnly
          aria-label={piece.done ? 'Done' : 'Not done'}
          className={styles.Tick}
        />
      )
    case 'marked':
      return (
        <Marked mark={piece.mark}>
          <Pieces of={piece.holds} />
        </Marked>
      )
    case 'fresh':
      return (
        <mark className={markStyles.Fresh} data-fresh>
          <Pieces of={piece.holds} />
        </mark>
      )
    case 'table':
      return (
        <table className={styles.Table}>
          <tbody>
            <Pieces of={piece.holds} />
          </tbody>
        </table>
      )
    case 'row':
      return (
        <tr>
          <Pieces of={piece.holds} />
        </tr>
      )
    case 'cell':
      return piece.head ? (
        <th scope="col" className={`${styles.Cell} ${styles.Named}`}>
          <div className={styles.Words}>
            <Pieces of={piece.holds} />
          </div>
        </th>
      ) : (
        <td className={styles.Cell}>
          <div className={styles.Words}>
            <Pieces of={piece.holds} />
          </div>
        </td>
      )
    case 'stress':
      return (
        <em>
          <Pieces of={piece.holds} />
        </em>
      )
    case 'strong':
      return (
        <strong>
          <Pieces of={piece.holds} />
        </strong>
      )
    case 'struck':
      return (
        <del>
          <Pieces of={piece.holds} />
        </del>
      )
    case 'outside':
      return (
        <Link href={piece.to} inline>
          <Pieces of={piece.holds} />
        </Link>
      )
    case 'page':
      return (
        <To path={piece.path} inline>
          {piece.text}
        </To>
      )
    case 'yet':
      return <Yet>{piece.text}</Yet>
    case 'nowhere':
      return (
        <>
          {piece.text} <Text className={styles.Muted}>({piece.why})</Text>
        </>
      )
  }
}

const KEPT = ['list', 'steps', 'topics', 'table', 'quote']

const nameOf = (piece: Piece) => (KEPT.includes(piece.is) ? piece.is : JSON.stringify(piece))

export function Pieces({ of }: { of: Piece[] }) {
  const keys = keysOf(of, nameOf)
  return of.map((piece, at) => <Shown {...piece} key={keys[at]} />)
}
