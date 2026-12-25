import { useSyncExternalStore } from 'react'
import { type Visit, markAsRead, showLine } from '../opening'
import { onSessions, sessionsSeen } from '../sessions'
import { Button, Text } from '../ui'
import styles from './news.module.css'

export function News({ visit }: { visit: Visit }) {
  const { lines, marked } = visit
  const isShown = lines.length > 0 || marked !== null
  const isBeside = useSyncExternalStore(onSessions, sessionsSeen).shown !== null
  return (
    <div className={isBeside ? styles.Within : styles.Room}>
      <div className={isShown ? styles.News : undefined}>
        <div aria-live="polite" className={styles.Lines}>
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
