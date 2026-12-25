import { type Visit, markAsRead, showLine } from '../opening'
import { Button, Text } from '../ui'
import styles from './news.module.css'

export function News({ visit }: { visit: Visit }) {
  const { lines, marked } = visit
  const isShown = lines.length > 0 || marked !== null
  return (
    <div className={isShown ? styles.News : undefined} data-news={isShown || undefined}>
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
      {isShown && (
        <Button size="small" onClick={() => markAsRead(visit)}>
          Mark as read
        </Button>
      )}
    </div>
  )
}
