import type { ReactNode } from 'react'
import type { LogLine, Mark } from '../../generated'
import { keysOf } from '../../shared/keys'
import { More, isMarkedItself, useCut } from '../../shared/text/cut'
import knownStyles from '../../shared/text/known.module.css'
import { Added, Marked, NEW } from '../../shared/text/mark'
import { Pieces } from '../../shared/text/pieces'
import { GitCommitIcon, Text, Timeline } from '../../ui'
import styles from './history.module.css'

const LINES = 5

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
      <Timeline aria-labelledby={named} className={knownStyles.Timeline} clipSidebar="both">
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
