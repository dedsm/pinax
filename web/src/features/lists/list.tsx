import { useId, useState } from 'react'
import type { ListGroup, ListRow, ListWords } from '../../generated'
import { keysOf } from '../../shared/keys'
import styles from '../../shared/list/list.module.css'
import { FIRST, Narrow, Row, narrowedIn } from '../../shared/list/row'
import { Button, CounterLabel, Heading, PageLayout, Text } from '../../ui'
import { RowMenu, isOpen } from '../work'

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
  const found = narrowedIn(groups, words)
  return (
    <PageLayout containerWidth="large">
      <PageLayout.Header>
        <Heading as="h1">{title}</Heading>
      </PageLayout.Header>
      <PageLayout.Content>
        <Narrow label={narrow} words={words} type={setWords} />
        {found.map((group) => (
          <Group {...group} key={group.name} />
        ))}
        {found.length === 0 && groups.length > 0 && <Text as="p">{none}</Text>}
      </PageLayout.Content>
    </PageLayout>
  )
}
