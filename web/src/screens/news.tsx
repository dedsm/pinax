import { useSyncExternalStore } from 'react'
import { type Visit, markAsRead, showLine } from '../opening'
import { onSessions, sessionsSeen } from '../sessions'
import { Button, Text } from '../ui'
import styles from './news.module.css'
import { Said } from './said'

const ENDED = 'This screen does not follow the store: `pinax web` has ended, or cannot watch it.'

export function News({ visit, following }: { visit: Visit; following: boolean }) {
  const { lines, marked } = visit
  const isShown = lines.length > 0 || marked !== null || !following
  const isBeside = useSyncExternalStore(onSessions, sessionsSeen).shown !== null
  return (
    <div className={isBeside ? styles.Within : styles.Room}>
      <div className={isShown ? styles.News : undefined}>
        <div aria-live="polite" className={styles.Lines}>
          {!following && <Said text={ENDED} />}
          {lines.map((line) => (
            <div key={line.page} className={styles.Line}>
              <Text>
                {line.page} {line.gone ? 'was removed.' : 'changed.'}
              </Text>
              {!line.gone && (
                <Button size="small" aria-label={`Show it: ${line.page}`} onClick={() => showLine(visit, line)}>
                  Show it
                </Button>
              )}
            </div>
          ))}
        </div>
        {(lines.length > 0 || marked) && (
          <Button size="small" onClick={() => markAsRead(visit)}>
            Mark as read
          </Button>
        )}
      </div>
    </div>
  )
}
