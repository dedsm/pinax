import { useContext, useId } from 'react'
import type { Piece } from '../../generated'
import { CheckCircleIcon, Checkbox, CircleIcon, Text, XIcon } from '../../ui'
import { keysOf } from '../keys'
import { Within } from './cut'
import { Marked, lifted } from './mark'
import { Pieces } from './pieces'
import styles from './topics.module.css'

type Topic = Extract<Piece, { is: 'topic' }>

function Stands({ topic, ticked, struck, stays, titled }: Topic & { titled: string }) {
  const { ticks } = useContext(Within)
  if (struck) return <XIcon className={styles.Muted} />
  if (ticks !== undefined && !stays)
    return (
      <Checkbox
        checked={ticked}
        aria-labelledby={titled}
        data-changes={ticks.placeOf(topic)}
        onChange={() => ticks.tick(topic, !ticked)}
      />
    )
  if (ticked) return <CheckCircleIcon aria-label="Talked about" className={styles.Done} />
  return <CircleIcon className={styles.Muted} />
}

function TopicRow(piece: Topic) {
  const titled = useId()
  const { mark, holds } = lifted(piece.holds)
  const [line, ...under] = holds
  const isThere = mark?.how !== 'gone'
  const said = line && <Pieces of={[line]} />
  return (
    <li className={styles.Topic}>
      {isThere && (
        <span className={styles.Stands}>
          <Stands {...piece} titled={titled} />
        </span>
      )}
      <div className={styles.Said}>
        <Marked mark={mark}>
          <div id={titled} className={piece.struck ? styles.Muted : undefined}>
            {piece.struck ? <del>{said}</del> : said}
          </div>
          {piece.carried !== null && (
            <Text as="div" size="small" className={styles.Muted}>
              {piece.carried}
            </Text>
          )}
          {under.length > 0 && (
            <div className={styles.Under}>
              <Pieces of={under} />
            </div>
          )}
        </Marked>
      </div>
    </li>
  )
}

const nameOf = (piece: Piece) => (piece.is === 'topic' ? piece.topic : '')

export function Topics({ holds }: Extract<Piece, { is: 'topics' }>) {
  const { named } = useContext(Within)
  const keys = keysOf(holds, nameOf)
  return (
    <ul aria-labelledby={named} className={styles.Topics}>
      {holds.map((piece, at) => piece.is === 'topic' && <TopicRow {...piece} key={keys[at]} />)}
    </ul>
  )
}
