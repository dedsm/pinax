import { type ReactNode, useId, useState } from 'react'
import type { ListGroup, ListRow, ListWords } from '../generated'
import { isOpen } from '../changing'
import { keysOf } from '../keys'
import { addressOf } from '../opening'
import { Button, CounterLabel, Heading, Link, PageLayout, SearchIcon, BlockedIcon, Text, TextInput } from '../ui'
import styles from './list.module.css'
import { At } from './at'
import { RowMenu } from './change'
import { KindIcon } from './side'
import { follow } from './to'

const FIRST = 20

const folded = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

function narrowed(rows: ListRow[], words: string) {
  const each = folded(words).split(/\s+/).filter(Boolean)
  return rows.filter(({ title }) => each.every((word) => folded(title).includes(word)))
}

interface RowProps extends Omit<ListRow, 'change'> {
  titled?: string
}

const Opens = ({ path, children }: Pick<ListRow, 'path'> & { children: ReactNode }) =>
  path === null ? (
    <div className={styles.Link}>{children}</div>
  ) : (
    <Link href={addressOf(path)} onClick={follow} className={styles.Link}>
      {children}
    </Link>
  )

export const Row = ({ title, path, kind, blocked, line, at, titled }: RowProps) => (
  <Opens path={path}>
    <span className={styles.Tile}>
      <KindIcon kind={kind} />
    </span>
    <span className={styles.Said}>
      <Text id={titled} weight="semibold" className={styles.Line}>
        {title}
      </Text>{' '}
      <span className={styles.Under}>
        {blocked !== null && (
          <Text size="medium" weight="semibold" className={styles.Blocked}>
            <BlockedIcon /> {blocked}
          </Text>
        )}{' '}
        {line !== null && (
          <Text size="medium" className={`${styles.Line} ${styles.Muted}`}>
            {line}
          </Text>
        )}
      </span>
    </span>{' '}
    {at !== null && <At {...at} />}
  </Opens>
)

function Listed({ row: { change, ...row }, isChanged }: { row: ListRow; isChanged: boolean }) {
  const titled = useId()
  return (
    <li className={isChanged ? `${styles.Row} ${styles.Changed}` : styles.Row}>
      <Row {...row} titled={titled} />
      {isChanged && <RowMenu change={change} titled={titled} />}
    </li>
  )
}

function Group({ name, rows }: ListGroup) {
  const named = useId()
  const [all, setAll] = useState(false)
  const shown = all ? rows : rows.slice(0, FIRST)
  const isChanged = rows.some(({ change }) => isOpen(change))
  const keys = keysOf(shown, ({ path, title }) => path ?? title)
  return (
    <section className={styles.Group}>
      <div className={styles.Head}>
        <Heading as="h2" variant="small" id={named}>
          {name}
        </Heading>
        <CounterLabel>{rows.length}</CounterLabel>
      </div>
      <ul aria-labelledby={named} className={styles.Sheet}>
        {shown.map((row, nth) => (
          <Listed key={keys[nth]} row={row} isChanged={isChanged} />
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
