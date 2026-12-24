import { type ReactNode, useId, useState } from 'react'
import type { ListGroup, ListRow, ListWords, Presses } from '../generated'
import { addressOf } from '../opening'
import {
  AlertIcon,
  Button,
  CalendarIcon,
  CounterLabel,
  Heading,
  Link,
  PageLayout,
  SearchIcon,
  Text,
  TextInput,
} from '../ui'
import styles from './list.module.css'
import { KINDS } from './side'
import { follow } from './to'

const FIRST = 20

const folded = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

function narrowed(rows: ListRow[], words: string) {
  const each = folded(words).split(/\s+/).filter(Boolean)
  return rows.filter(({ title }) => each.every((word) => folded(title).includes(word)))
}

const PRESSES: Record<Presses, { look: string | undefined; icon: ReactNode }> = {
  late: { look: styles.Late, icon: <AlertIcon /> },
  today: { look: styles.Today, icon: <CalendarIcon /> },
  nothing: { look: styles.Muted, icon: null },
}

const Row = ({ title, path, kind, line, at }: ListRow) => (
  <li className={styles.Row}>
    <Link href={addressOf(path)} onClick={follow} className={styles.Link}>
      <span className={styles.Tile}>{KINDS[kind]}</span>
      <span className={styles.Said}>
        <Text weight="semibold">{title}</Text>{' '}
        {line !== null && (
          <Text size="medium" className={styles.Muted}>
            {line}
          </Text>
        )}
      </span>{' '}
      {at !== null && (
        <Text
          size="medium"
          weight={at.presses === 'nothing' ? 'normal' : 'semibold'}
          className={`${styles.At} ${PRESSES[at.presses].look}`}
        >
          {PRESSES[at.presses].icon} {at.said}
        </Text>
      )}
    </Link>
  </li>
)

function Group({ name, rows }: ListGroup) {
  const named = useId()
  const [all, setAll] = useState(false)
  const shown = all ? rows : rows.slice(0, FIRST)
  return (
    <section className={styles.Group}>
      <div className={styles.Head}>
        <Heading as="h2" variant="small" id={named}>
          {name}
        </Heading>
        <CounterLabel>{rows.length}</CounterLabel>
      </div>
      <ul aria-labelledby={named} className={styles.Sheet}>
        {shown.map((row) => (
          <Row {...row} key={row.path} />
        ))}
      </ul>
      {shown.length < rows.length && (
        <Button variant="invisible" onClick={() => setAll(true)}>{`Show ${rows.length - shown.length} more`}</Button>
      )}
    </section>
  )
}

export function ListScreen({ title, narrow, none, groups }: ListWords) {
  const [words, setWords] = useState('')
  const found = groups
    .map((group) => ({ ...group, rows: narrowed(group.rows, words) }))
    .filter(({ rows }) => rows.length > 0)
  return (
    <PageLayout containerWidth="large">
      <PageLayout.Header>
        <Heading as="h1">{title}</Heading>
      </PageLayout.Header>
      <PageLayout.Content>
        <TextInput
          aria-label={narrow}
          placeholder={narrow}
          leadingVisual={SearchIcon}
          value={words}
          onChange={(event) => setWords(event.target.value)}
          className={styles.Narrow}
        />
        {found.map((group) => (
          <Group {...group} key={group.name} />
        ))}
        {found.length === 0 && groups.length > 0 && <Text as="p">{none}</Text>}
      </PageLayout.Content>
    </PageLayout>
  )
}
