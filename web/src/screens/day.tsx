import type { GroupWords, PageWords, RowWords } from '../generated'
import { keysOf } from '../keys'
import { Details, Heading, PageLayout, Stack, Text } from '../ui'
import styles from './day.module.css'
import { Changed } from './mark'
import { Said } from './said'
import { To } from './to'

const Row = ({ why, overdue, days, title, path, line, isChanged }: RowWords & { isChanged?: boolean }) => (
  <li className={styles.Row} data-marked={isChanged ? (path ?? title) : undefined}>
    <Stack gap="none">
      <Text weight="semibold" className={overdue ? styles.Overdue : undefined}>
        {why}
      </Text>
      {days && (
        <Text size="small" className={styles.Muted}>
          {days}
        </Text>
      )}
      {isChanged && (
        <span>
          <Changed />
        </span>
      )}
    </Stack>
    <Stack gap="none" className={styles.Item}>
      <Text weight="semibold">{path ? <To path={path}>{title}</To> : title}</Text>
      {line && <Text className={styles.Muted}>{line}</Text>}
    </Stack>
  </li>
)

const Group = ({ count, name, items }: GroupWords) => (
  <Details className={styles.Group}>
    <Details.Summary className={styles.Count}>{count}</Details.Summary>
    <ul aria-label={name} className={styles.Rows}>
      {items.map((item, at) => (
        <Row {...item} key={at} />
      ))}
    </ul>
  </Details>
)

export function DayScreen({ words, marked }: { words: PageWords; marked: number[] }) {
  const keys = keysOf(words.picks)
  return (
    <PageLayout containerWidth="large">
      <PageLayout.Header>
        <Heading as="h1">{words.date}</Heading>
        <Stack gap="none">
          <Text>{words.counts}</Text>
          {words.limits.map((limit) => (
            <Text key={limit}>{limit}</Text>
          ))}
          {words.balance && <Text className={styles.Muted}>{words.balance}</Text>}
        </Stack>
      </PageLayout.Header>
      <PageLayout.Content>
        {words.picks.length > 0 ? (
          <ol aria-label="Pick" className={styles.Rows}>
            {words.picks.map((pick, at) => (
              <Row {...pick} isChanged={marked.includes(at)} key={keys[at]} />
            ))}
          </ol>
        ) : (
          <Text as="p">{words.nothing}</Text>
        )}
        {words.groups.length > 0 && (
          <Stack direction="horizontal" gap="condensed" wrap="wrap" align="baseline">
            <Text>{words.left_out}</Text>
            {words.groups.map((group) => (
              <Group {...group} key={group.name} />
            ))}
          </Stack>
        )}
        {words.sources.length > 0 && (
          <footer className={styles.Foot}>
            {words.sources.map((source) => (
              <Said key={source} text={source} />
            ))}
          </footer>
        )}
      </PageLayout.Content>
    </PageLayout>
  )
}
