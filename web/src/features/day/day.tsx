import { useContext, useId, useState } from 'react'
import type {
  AboutWords,
  CalendarWords,
  CarryWords,
  DateWords,
  DayMark,
  EntryWords,
  GroupWords,
  PageWords,
  RowWords,
} from '../../generated'
import { COMPUTER, DAY, addressOf } from '../../shared/address'
import { KindIcon } from '../../shared/kind'
import { At } from '../../shared/list/at'
import { follow } from '../../shared/opening/to'
import { BesideASession } from '../../shared/sheet/sheet'
import { Words } from '../../shared/text/said'
import {
  Blankslate,
  BlockedIcon,
  Button,
  CounterLabel,
  Heading,
  InfoIcon,
  Label,
  Link,
  PageLayout,
  ProgressBar,
  SunIcon,
  Text,
} from '../../ui'
import { NewerMessage } from '../computer'
import { ReportsMessage } from '../reports'
import { NotStarted, PageSessions, SessionsOff, useWhyOff } from '../sessions'
import { Settle } from '../tasks'
import { RowMenu } from '../work'
import styles from './day.module.css'

const Title = ({ path, title, size, id }: { path: string | null; title: string; size?: 'medium'; id?: string }) =>
  path === null ? (
    <Text id={id} weight="semibold" size={size}>
      {title}
    </Text>
  ) : (
    <Link href={addressOf(path)} onClick={follow} className={styles.Link}>
      <Text id={id} weight="semibold" size={size}>
        {title}
      </Text>
    </Link>
  )

function Row({ row, mark }: { row: RowWords; mark?: DayMark }) {
  const { kind, title, path, flags, line, at, change, settles, id } = row
  const titled = useId()
  return (
    <li
      className={path === null ? styles.Row : `${styles.Row} ${styles.Opens}`}
      data-row={id}
      data-marked={mark ? (path ?? title) : undefined}
    >
      <span className={styles.Tile}>
        <KindIcon kind={kind} />
      </span>
      <div className={styles.Said}>
        <div className={styles.Line}>
          <Title path={path} title={title} id={titled} />
          {mark && <Label variant="accent">{mark.new ? 'New' : 'Changed just now'}</Label>}
        </div>
        {(flags.length > 0 || line !== null) && (
          <div className={styles.Line}>
            {flags.map(({ said, blocked }) => (
              <Text
                key={said}
                size="medium"
                weight={blocked ? 'semibold' : 'normal'}
                className={blocked ? styles.Blocked : styles.Muted}
              >
                {blocked && <BlockedIcon />} <span>{said}</span>
              </Text>
            ))}
            {line !== null && (
              <Text size="medium" className={styles.Muted}>
                {line}
              </Text>
            )}
          </div>
        )}
      </div>
      {at !== null && <At {...at} />}
      {settles ? (
        <Settle settles={settles} text={title} titled={titled} tick />
      ) : (
        <RowMenu change={change} titled={titled} />
      )}
    </li>
  )
}

const More = ({ hidden, show }: { hidden: number; show: () => void }) =>
  hidden > 0 && (
    <div className={styles.More}>
      <Button variant="invisible" onClick={show}>{`Show ${hidden} more`}</Button>
    </div>
  )

function Group({ group, marks, sheet }: { group: GroupWords; marks: Map<string, DayMark>; sheet?: boolean }) {
  const [all, setAll] = useState(false)
  const { name, rows, shown } = group
  const seen = all || rows.slice(shown).some(({ id }) => marks.has(id)) ? rows : rows.slice(0, shown)
  return (
    <section className={sheet ? styles.Part : styles.List}>
      <div className={sheet ? styles.Band : styles.Head}>
        <Heading as="h2" variant="small" data-heads={name} className={sheet ? styles.Title : undefined}>
          {name}
        </Heading>
        <CounterLabel>{rows.length}</CounterLabel>
      </div>
      <div className={sheet ? undefined : styles.Sheet}>
        <ul aria-label={name} data-rows={name} className={styles.Rows}>
          {seen.map((row) => (
            <Row row={row} mark={marks.get(row.id)} key={row.id} />
          ))}
        </ul>
        <More hidden={rows.length - seen.length} show={() => setAll(true)} />
      </div>
    </section>
  )
}

const Entry = ({ kind, title, path, line }: EntryWords) => (
  <div className={styles.Entry}>
    <Title path={path} title={title} size="medium" />
    <Text size="small" className={styles.Muted}>
      <KindIcon kind={kind} /> <span>{line}</span>
    </Text>
  </div>
)

const Day = ({ weekday, day, month, entries }: DateWords) => (
  <li className={styles.Date}>
    <div className={styles.Calendar}>
      <Text size="small" className={styles.Muted}>
        {weekday}
      </Text>
      <Text weight="semibold">{day}</Text>
      <Text size="small" className={styles.Muted}>
        {month}
      </Text>
    </div>
    <div className={styles.Said}>
      {entries.map((entry) => (
        <Entry {...entry} key={entry.id} />
      ))}
    </div>
  </li>
)

function Coming({ name, dates, shown }: CalendarWords) {
  const [all, setAll] = useState(false)
  const seen = all ? dates : dates.slice(0, shown)
  const hidden = dates.slice(seen.length).reduce((sum, { entries }) => sum + entries.length, 0)
  return (
    <section>
      <Heading as="h2" variant="small" className={`${styles.Title} ${styles.Muted}`}>
        {name}
      </Heading>
      <ul aria-label={name} className={styles.Rows}>
        {seen.map((date) => (
          <Day {...date} key={`${date.day} ${date.month} ${date.entries[0]?.id}`} />
        ))}
      </ul>
      <More hidden={hidden} show={() => setAll(true)} />
    </section>
  )
}

const Carry = ({ name, limits }: CarryWords) => (
  <section>
    <Heading as="h2" variant="small" className={`${styles.Title} ${styles.Muted}`}>
      {name}
    </Heading>
    <ul aria-label={name} className={styles.Rows}>
      {limits.map(({ name, said, over, count, max }) => (
        <li key={name} className={styles.Limit}>
          <div className={styles.Line}>
            <Text weight="semibold" size="medium" className={styles.Name}>
              {name}
            </Text>
            <Text size="medium" className={styles.Muted}>
              {said}
            </Text>
            {over !== null && (
              <Text size="medium" className={styles.Over}>
                {over}
              </Text>
            )}
          </div>
          <ProgressBar
            aria-label={name}
            progress={Math.min(100, (100 * count) / max)}
            barSize="small"
            bg="accent.emphasis"
          />
        </li>
      ))}
    </ul>
  </section>
)

const About = ({ name, said }: AboutWords) => (
  <section className={styles.Muted}>
    <Heading as="h2" variant="small" className={`${styles.Title} ${styles.Muted}`}>
      {name}
    </Heading>
    {said.map(({ text, syncs }) => (
      <div key={text} className={styles.Source}>
        <InfoIcon />
        <Text size="medium">
          {syncs ? (
            <Link href={COMPUTER} inline onClick={follow}>
              <Words text={text} />
            </Link>
          ) : (
            <Words text={text} />
          )}
        </Text>
      </div>
    ))}
  </section>
)

export function DayScreen({ words, marked }: { words: PageWords; marked: DayMark[] }) {
  const marks = new Map(marked.map((mark) => [mark.id, mark]))
  const { date, said, nothing, groups, lists, coming, carry, about } = words
  const isNarrowed = useContext(BesideASession)
  const off = useWhyOff()
  const beside = (coming || carry || about || off !== null) && (
    <div className={styles.Beside}>
      {coming && <Coming {...coming} />}
      {carry && <Carry {...carry} />}
      {about && <About {...about} />}
      {off !== null && <SessionsOff why={off} />}
    </div>
  )
  return (
    <PageLayout containerWidth="xlarge">
      <PageLayout.Header>
        <NewerMessage />
        <ReportsMessage told={words.reports} />
        <div className={styles.Named}>
          <Heading as="h1">{date}</Heading>
          <div className={styles.Session}>
            <PageSessions address={DAY} />
          </div>
        </div>
        <NotStarted address={DAY} />
        <Text as="p" className={`${styles.Sentence} ${styles.Muted}`}>
          {said}
        </Text>
      </PageLayout.Header>
      <PageLayout.Content>
        {nothing && (
          <div className={styles.Sheet}>
            <Blankslate>
              <Blankslate.Visual>
                <SunIcon size="medium" />
              </Blankslate.Visual>
              <Blankslate.Heading as="h2">{nothing.title}</Blankslate.Heading>
              {nothing.text !== null && <Blankslate.Description>{nothing.text}</Blankslate.Description>}
            </Blankslate>
          </div>
        )}
        {groups.length > 0 && (
          <div className={styles.Sheet}>
            {groups.map((group) => (
              <Group group={group} marks={marks} sheet key={group.name} />
            ))}
          </div>
        )}
        {lists.length > 0 && (
          <div className={styles.Lists}>
            {lists.map((group) => (
              <Group group={group} marks={marks} key={group.name} />
            ))}
          </div>
        )}
        {isNarrowed && beside && <div className={styles.Under}>{beside}</div>}
      </PageLayout.Content>
      {!isNarrowed && beside && (
        <PageLayout.Pane position="end" aria-label="Beside the day">
          {beside}
        </PageLayout.Pane>
      )}
    </PageLayout>
  )
}
