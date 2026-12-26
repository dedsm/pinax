import { Button, IconButton, Text, XIcon } from '../../ui'
import styles from './news.module.css'
import { hideLine, isOfAPage, markAsRead, showLine } from './opening'
import type { Visit } from './visit'

export function News({ visit }: { visit: Visit }) {
  const { lines, marked } = visit
  const isOfPages = isOfAPage(visit)
  const isShown = lines.length > 0 || (marked !== null && !isOfPages)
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
            {isOfPages && (
              <IconButton
                aria-label={`Hide it: ${line.page}`}
                icon={XIcon}
                size="small"
                variant="invisible"
                onClick={() => hideLine(visit, line)}
              />
            )}
          </div>
        ))}
      </div>
      {isShown && !isOfPages && (
        <Button size="small" onClick={() => markAsRead(visit)}>
          Mark as read
        </Button>
      )}
    </div>
  )
}
