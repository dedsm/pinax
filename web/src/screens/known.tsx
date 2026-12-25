import { type ReactNode, useContext } from 'react'
import type { LogLine, Mark, Piece } from '../generated'
import { keysOf } from '../keys'
import { CheckIcon, DotFillIcon, GitCommitIcon, Heading, HistoryIcon, MilestoneIcon, Text, Timeline } from '../ui'
import { More, Within, isMarkedItself, useCut } from './cut'
import styles from './known.module.css'
import { Added, Marked, NEW } from './mark'
import { Pieces, isMarked } from './pieces'

type Of<Is extends Piece['is']> = Extract<Piece, { is: Is }>

const LINES = 5

function lifted(holds: Piece[]): { mark: Mark | null; holds: Piece[] } {
  const [only] = holds
  return only?.is === 'marked' ? only : { mark: null, holds }
}

function Step({ reached, next, at, holds }: Of<'step'>) {
  const said = lifted(holds)
  const tone = reached === true ? styles.Reached : reached === false ? styles.Ahead : ''
  return (
    <Timeline.Item aria-current={next ? 'step' : undefined}>
      <Timeline.Badge variant={reached ? 'done' : next ? 'accent' : undefined}>
        {reached ? <CheckIcon aria-label="Reached" /> : reached === false ? <MilestoneIcon /> : <DotFillIcon />}
      </Timeline.Badge>
      <Timeline.Body>
        <Marked mark={said.mark}>
          <div className={styles.Dated}>
            <div className={`${styles.Said} ${tone}`}>
              <Pieces of={said.holds} />
            </div>
            {at && (
              <Text size="medium" className={styles.At}>
                {at.said}
              </Text>
            )}
          </div>
        </Marked>
      </Timeline.Body>
    </Timeline.Item>
  )
}

export function Steps({ holds }: Of<'steps'>) {
  const { first, named } = useContext(Within)
  const { shown, ...more } = useCut(holds, first, isMarked)
  const keys = keysOf(shown)
  return (
    <>
      <Timeline aria-labelledby={named} className={styles.Timeline} clipSidebar="both">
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
        <Text size="medium" className={styles.At}>
          {at.said}
        </Text>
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

export const Decisions = ({ of }: { of: Piece[] }) => {
  const keys = keysOf(of)
  return (
    <Timeline className={styles.Timeline} clipSidebar="start">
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

function Entry({ mark, children }: { mark: Mark | null; children: (added: ReactNode) => ReactNode }) {
  if (mark?.how !== 'new') return <Marked mark={mark}>{children(null)}</Marked>
  return (
    <div data-marked="">
      {children(
        <>
          {' '}
          <Added>{NEW}</Added>
        </>,
      )}
    </div>
  )
}

export function History({ of, named }: { of: LogLine[]; named: string }) {
  const { shown, ...more } = useCut(of, LINES, isMarkedItself)
  const keys = keysOf(shown)
  return (
    <>
      <Timeline aria-labelledby={named} className={styles.Timeline} clipSidebar="both">
        {shown.map(({ at, line, mark }, nth) => (
          <Timeline.Item condensed key={keys[nth]}>
            <Timeline.Badge>
              <GitCommitIcon />
            </Timeline.Badge>
            <Timeline.Body>
              <Entry mark={mark}>
                {(added) => (
                  <div className={styles.Entry}>
                    <Text size="medium">{at?.said}</Text>
                    <Text size="medium" className={styles.Line}>
                      <Pieces of={line} />
                      {added}
                    </Text>
                  </div>
                )}
              </Entry>
            </Timeline.Body>
          </Timeline.Item>
        ))}
      </Timeline>
      <More {...more} />
    </>
  )
}
