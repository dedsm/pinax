import { useContext } from 'react'
import type { Piece } from '../../generated'
import { CheckIcon, DotFillIcon, Heading, HistoryIcon, MilestoneIcon, Text, Timeline } from '../../ui'
import { keysOf } from '../keys'
import { More, Within, useCut } from './cut'
import styles from './known.module.css'
import { Marked, lifted } from './mark'
import { Pieces, isMarked } from './pieces'

type Of<Is extends Piece['is']> = Extract<Piece, { is: Is }>

function Step({ reached, next, at, milestone, holds }: Of<'step'>) {
  const { milestones } = useContext(Within)
  const day = milestone && milestones?.day(milestone, at?.said)
  const said = lifted(holds)
  const tone = reached === true ? styles.Reached : reached === false ? styles.Ahead : ''
  return (
    <Timeline.Item aria-current={next ? 'step' : undefined}>
      <Timeline.Badge variant={reached ? 'done' : next ? 'accent' : undefined}>
        {reached ? <CheckIcon aria-label="Reached" /> : reached === false ? <MilestoneIcon /> : <DotFillIcon />}
      </Timeline.Badge>
      <Timeline.Body>
        <Marked mark={said.mark}>
          <div className={`${styles.Dated} ${milestones ? styles.Settled : ''} ${day ? styles.Open : ''}`}>
            <div className={`${styles.Said} ${tone}`}>
              <Pieces of={said.holds} />
            </div>
            {day ??
              (at && (
                <Text size="medium" className={styles.At}>
                  {at.said}
                </Text>
              ))}
            {milestones && <div className={styles.Settles}>{milestone && milestones.settle(milestone)}</div>}
          </div>
        </Marked>
      </Timeline.Body>
    </Timeline.Item>
  )
}

export function Steps({ holds }: Of<'steps'>) {
  const { first, named, milestones } = useContext(Within)
  const { shown, ...more } = useCut(holds, first, isMarked)
  const keys = keysOf(shown)
  return (
    <>
      <Timeline aria-labelledby={named} className={styles.Timeline} clipSidebar={milestones ? undefined : 'both'}>
        {shown.map((step, at) => step.is === 'step' && <Step {...step} key={keys[at]} />)}
      </Timeline>
      <More {...more} />
    </>
  )
}

function Decision({ struck, at, holds }: Of<'decision'>) {
  const [title, ...reason] = holds
  const words = title && 'holds' in title && <Pieces of={title.holds} />
  return (
    <>
      <div className={styles.Dated}>
        <Heading as="h3" variant="small" className={`${styles.Title} ${struck ? styles.Struck : ''}`}>
          {struck ? <del>{words}</del> : words}
        </Heading>{' '}
        {at && (
          <Text size="medium" className={styles.At}>
            {at.said}
          </Text>
        )}
      </div>
      {reason.length > 0 && (
        <div className={`${styles.Reason} ${struck ? styles.Struck : ''}`}>
          <Pieces of={reason} />
        </div>
      )}
    </>
  )
}

export function decisionOf(piece: Piece): Of<'decision'> | undefined {
  if (piece.is === 'decision') return piece
  const held = piece.is === 'marked' ? piece.holds[0] : undefined
  return held?.is === 'decision' ? held : undefined
}

export const Decisions = ({ of, ends = false }: { of: Piece[]; ends?: boolean }) => {
  const { named } = useContext(Within)
  const keys = keysOf(of)
  return (
    <Timeline aria-labelledby={named} className={styles.Timeline} clipSidebar={ends ? 'both' : 'start'}>
      {of.map((piece, at) => {
        const decision = decisionOf(piece)
        return (
          decision && (
            <Timeline.Item key={keys[at]}>
              <Timeline.Badge>{decision.struck ? <HistoryIcon /> : <CheckIcon />}</Timeline.Badge>
              <Timeline.Body>
                <Marked mark={piece.is === 'marked' ? piece.mark : null}>
                  <Decision {...decision} />
                </Marked>
              </Timeline.Body>
            </Timeline.Item>
          )
        )
      })}
    </Timeline>
  )
}
