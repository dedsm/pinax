import { useId } from 'react'
import type { DoneShown, MeetingUndated, MovedShown, SinceShown } from '../../generated'
import { keysOf } from '../../shared/keys'
import { KindIcon } from '../../shared/kind'
import { Since } from '../../shared/list/at'
import { To } from '../../shared/opening/to'
import { Lead } from '../../shared/sheet/lead'
import { Titled } from '../../shared/sheet/sheet'
import sheetStyles from '../../shared/sheet/sheet.module.css'
import { More, isMarkedItself, useCut } from '../../shared/text/cut'
import { Marked } from '../../shared/text/mark'
import { Pieces } from '../../shared/text/pieces'
import { CheckCircleIcon, CommentDiscussionIcon, Heading, Text } from '../../ui'
import { PrepareButton } from '../sessions'
import styles from './prepared.module.css'

export const SINCE = 'Since you last met'
const DONE = 'Done between you'
const NOTHING_NEW = 'Nothing new on the work of this meeting.'
const PAGES = 6

function Moved({ page, kind, stands, news, mark }: MovedShown) {
  const keys = keysOf(news)
  return (
    <li className={styles.Page}>
      <Marked mark={mark} page={page.path}>
        <div className={styles.Row}>
          <span className={styles.Icon}>
            <KindIcon kind={kind} />
          </span>
          <div className={styles.Said}>
            <div className={styles.Head}>
              <Text size="medium" weight="semibold" className={styles.Title}>
                <To path={page.path}>{page.title}</To>
              </Text>
              {stands && (
                <span className={styles.Edge}>
                  <Since {...stands} />
                </span>
              )}
            </div>
            {news.map((said, nth) => (
              <Text as="div" size="medium" className={styles.News} key={keys[nth]}>
                <Pieces of={said} />
              </Text>
            ))}
          </div>
        </div>
      </Marked>
    </li>
  )
}

function Done({ of }: { of: DoneShown[] }) {
  const id = useId()
  return (
    <div className={styles.Done}>
      <span className={`${styles.Icon} ${styles.Kept}`}>
        <CheckCircleIcon />
      </span>
      <div className={styles.Said}>
        <Heading as="h3" variant="small" id={id} className={styles.Between}>
          {DONE}
        </Heading>
        <ul aria-labelledby={id} className={styles.List}>
          {of.map(({ id: task, said, day, mark }) => (
            <li key={task}>
              <Marked mark={mark}>
                <div className={`${styles.Head} ${styles.Muted}`}>
                  <Text size="medium" className={styles.Title}>
                    {said}
                  </Text>
                  <Text size="medium" className={styles.Edge}>
                    {day.said}
                  </Text>
                </div>
              </Marked>
            </li>
          ))}
        </ul>
      </div>
    </div>
  )
}

export function SinceMet({ day, pages, done, id, address }: SinceShown & { id: string; address: string }) {
  const { shown, ...more } = useCut(pages, PAGES, isMarkedItself)
  return (
    <section className={sheetStyles.Section}>
      <Titled id={id} name={SINCE}>
        <Text size="small" className={sheetStyles.Caption}>
          {day.said}
        </Text>
        <PrepareButton address={address} />
      </Titled>
      {pages.length > 0 && (
        <ul aria-labelledby={id} className={styles.List}>
          {shown.map((page) => (
            <Moved {...page} key={page.page.path} />
          ))}
        </ul>
      )}
      <More {...more} />
      {done.length > 0 && <Done of={done} />}
      {pages.length + done.length === 0 && (
        <Text as="p" size="medium" className={`${styles.None} ${styles.Muted}`}>
          {NOTHING_NEW}
        </Text>
      )}
    </section>
  )
}

export const Undated = ({ label, said }: MeetingUndated) => (
  <Lead icon={<CommentDiscussionIcon />}>
    <Text as="div" size="small" className={styles.Muted}>
      {label}
    </Text>
    <Text weight="semibold">{said}</Text>
  </Lead>
)
