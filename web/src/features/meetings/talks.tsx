import { useId } from 'react'
import type { HeldRow, MeetingToCome, PromiseShown, RegularShown, Side, Talking, TalksShown } from '../../generated'
import { keysOf } from '../../shared/keys'
import { At, Since } from '../../shared/list/at'
import { To } from '../../shared/opening/to'
import { Lead } from '../../shared/sheet/lead'
import { ITEMS, Titled } from '../../shared/sheet/sheet'
import sheetStyles from '../../shared/sheet/sheet.module.css'
import { More, isMarkedItself, useCut } from '../../shared/text/cut'
import { Marked } from '../../shared/text/mark'
import { Pieces } from '../../shared/text/pieces'
import { CommentDiscussionIcon, CounterLabel, Heading, Text } from '../../ui'
import { Settle } from '../tasks'
import styles from './talks.module.css'
import { TopicBox } from './topic'

export const BETWEEN = 'Between you'
export const ALSO = 'Also in'
const NONE = 'No topics or decisions here'

const isThere = ({ mark }: Pick<RegularShown, 'mark'>) => mark?.how !== 'gone'

export function ToCome({
  label,
  at,
  day,
  path,
  of,
  topics,
  more,
  adds,
  mark,
  address,
}: MeetingToCome & { address: string }) {
  const keys = keysOf(topics)
  return (
    <Lead icon={<CommentDiscussionIcon />}>
      {!isThere({ mark }) && <Text weight="semibold">{day.said}</Text>}
      <Marked mark={mark} page={path}>
        <div className={styles.Label}>
          <Text size="small" className={styles.Muted}>
            {label}
          </Text>
          {at && <At {...at} />}
        </div>
        <div className={styles.When}>
          <Text weight="semibold">
            <To path={path}>{day.said}</To>
          </Text>
          {of !== null && <Text>{of}</Text>}
        </div>
        {topics.length > 0 && (
          <ul className={styles.Topics}>
            {topics.map((topic, nth) => (
              <li key={keys[nth]} className={styles.Topic}>
                <Pieces of={topic} />
              </li>
            ))}
          </ul>
        )}
        {more > 0 && (
          <Text as="p" size="small" className={`${styles.More} ${styles.Muted}`}>
            {`${more} more`}
          </Text>
        )}
      </Marked>
      {adds && isThere({ mark }) && <TopicBox adds={adds} address={address} />}
    </Lead>
  )
}

function Promised({ id, said, path, since, settles, mark }: PromiseShown) {
  const titled = useId()
  return (
    <li className={styles.Promise} data-row={id}>
      <div className={styles.Promised}>
        <Marked mark={mark}>
          <Text as="div" size="medium" id={titled}>
            {path === null ? said : <To path={path}>{said}</To>}
          </Text>
          {since && (
            <div className={styles.Label}>
              <Since {...since} />
            </div>
          )}
        </Marked>
      </div>
      {settles && isThere({ mark }) && <Settle settles={settles} text={said} titled={titled} />}
    </li>
  )
}

function Owed({ name, promises }: Side) {
  const id = useId()
  return (
    <div>
      <Heading as="h3" variant="small" id={id} data-heads={name} className={styles.Side}>
        {name}
      </Heading>
      {!promises.some(isThere) && (
        <Text as="p" size="medium" className={`${styles.None} ${styles.Muted}`}>
          Nothing
        </Text>
      )}
      {promises.length > 0 && (
        <ul aria-labelledby={id} data-rows={name} className={styles.Rows}>
          {promises.map((promise) => (
            <Promised {...promise} key={promise.id} />
          ))}
        </ul>
      )}
    </div>
  )
}
function Held({ day, path, decisions, topics, mark }: HeldRow) {
  const [decided, talked] = [keysOf(decisions), keysOf(topics)]
  return (
    <li className={styles.Held}>
      <Marked mark={mark} page={path}>
        <div className={styles.Row}>
          <Text size="medium">
            <To path={path}>{day.said}</To>
          </Text>
          <div className={styles.Said}>
            {decisions.map((decision, nth) => (
              <Text as="div" weight="semibold" key={decided[nth]}>
                <Pieces of={decision} />
              </Text>
            ))}
            {decisions.length + topics.length === 0 && (
              <Text as="div" size="medium" className={styles.Muted}>
                {NONE}
              </Text>
            )}
            {topics.length > 0 && (
              <Text as="div" size="medium" className={`${styles.Talked} ${styles.Muted}`}>
                {topics.map((topic, nth) => (
                  <span key={talked[nth]}>
                    {nth > 0 && ' · '}
                    <Pieces of={topic} />
                  </span>
                ))}
              </Text>
            )}
          </div>
        </div>
      </Marked>
    </li>
  )
}

function Regular({ of }: { of: RegularShown[] }) {
  const isOne = of.length === 1
  return (
    <ul className={styles.Regular}>
      {of.map(({ page, held, mark }) => (
        <li key={page.path}>
          <Marked mark={mark} page={page.path}>
            <div className={styles.When}>
              {!isOne && <Text size="medium">{page.title}</Text>}
              <Text size="medium">
                <To path={page.path}>{held}</To>
              </Text>
            </div>
          </Marked>
        </li>
      ))}
    </ul>
  )
}

function Talks({ name, often, rows, held, regular, id }: TalksShown & { id: string }) {
  const { shown, ...more } = useCut(rows, ITEMS, isMarkedItself)
  return (
    <section className={sheetStyles.Section}>
      <Titled id={id} name={name}>
        {regular.length === 0 && <CounterLabel>{held}</CounterLabel>}
        {often && (
          <div className={sheetStyles.Caption}>
            <Marked mark={often.mark}>
              <Text size="small">
                <Pieces of={often.said} />
              </Text>
            </Marked>
          </div>
        )}
      </Titled>
      {rows.length > 0 && (
        <ul aria-labelledby={id} className={styles.Rows}>
          {shown.map((row) => (
            <Held {...row} key={row.path} />
          ))}
        </ul>
      )}
      <More {...more} />
      {regular.length > 0 && <Regular of={regular} />}
    </section>
  )
}

function Groups({ of }: { of: RegularShown[] }) {
  const id = useId()
  return (
    <div className={`${sheetStyles.Section} ${styles.Also}`}>
      <Text size="medium" className={styles.Muted} id={id}>
        {ALSO}
      </Text>
      <ul aria-labelledby={id} className={styles.Groups}>
        {of.map(({ page, mark }) => (
          <li key={page.path}>
            <Marked mark={mark} page={page.path}>
              <Text size="medium">
                <To path={page.path}>{page.title}</To>
              </Text>
            </Marked>
          </li>
        ))}
      </ul>
    </div>
  )
}

export const namesOf = ({ between, talks }: Talking): string[] => [
  ...(between.length > 0 ? [BETWEEN] : []),
  ...(talks ? [talks.name] : []),
]

export function Talked({ between, talks, groups, ids }: Talking & { ids: string[] }) {
  return (
    <>
      {between.length > 0 && (
        <section className={sheetStyles.Section}>
          <Titled id={ids[0] ?? ''} name={BETWEEN} />
          <div className={styles.Sides}>
            {between.map((side) => (
              <Owed {...side} key={side.name} />
            ))}
          </div>
        </section>
      )}
      {talks && <Talks {...talks} id={ids[between.length > 0 ? 1 : 0] ?? ''} />}
      {groups.length > 0 && <Groups of={groups} />}
    </>
  )
}
